//! Data-folder I/O shared by the WASM plugins and the native chunk generator.
//! Read mistakes must never turn into an implicit reset of an existing file.
use std::fs;
use std::io;
use std::path::Path;

use serde::{Serialize, de::DeserializeOwned};
use toml_edit::{DocumentMut, Item, Table, Value};

#[path = "atomic.rs"]
mod atomic;
pub use atomic::write_atomic;

fn label(path: &Path) -> &str {
    path.file_name().and_then(|n| n.to_str()).unwrap_or("config.toml")
}

/// A parse error can quote a token, webhook, password or a whole line of
/// configuration. Report where to look without echoing that line in chat.
fn parse<T: DeserializeOwned>(path: &Path, text: &str) -> Result<T, String> {
    toml::from_str(text).map_err(|e| {
        let at = e.span().map_or(0, |s| s.start.min(text.len()));
        let line = text.as_bytes()[..at].iter().filter(|&&b| b == b'\n').count() + 1;
        format!("{} (TOML, line {line})", label(path))
    })
}

fn add_missing(doc: &mut Table, known: &Table) -> bool {
    let mut changed = false;
    for (key, item) in known.iter() {
        match doc.get_mut(key) {
            None => {
                doc.insert(key, item.clone());
                changed = true;
            }
            Some(Item::Table(existing)) => {
                if let Some(table) = item.as_table() {
                    changed |= add_missing(existing, table);
                }
            }
            // Values, inline tables and arrays belong to the server owner.
            Some(_) => {}
        }
    }
    changed
}

/// Fill new options without re-serializing the owner's document. Only commit
/// a migration if the new text still parses to the exact same typed settings.
fn expanded<T: Serialize + DeserializeOwned>(text: &str, cfg: &T) -> Option<String> {
    let mut doc: DocumentMut = text.parse().ok()?;
    let known = toml::to_string_pretty(cfg).ok()?.parse::<DocumentMut>().ok()?;
    if !add_missing(doc.as_table_mut(), known.as_table()) {
        return None;
    }
    let updated = doc.to_string();
    let round_trip = toml::from_str::<T>(&updated).ok()?;
    (toml::Value::try_from(&round_trip).ok()? == toml::Value::try_from(cfg).ok()?).then_some(updated)
}

pub fn read_config<T: Serialize + DeserializeOwned>(path: &Path, initial: impl FnOnce() -> T) -> Result<T, String> {
    let text = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            let cfg = initial();
            let text = toml::to_string_pretty(&cfg).map_err(|_| format!("{} (TOML)", label(path)))?;
            write_atomic(path, text.as_bytes()).map_err(|e| format!("{} ({e})", label(path)))?;
            return Ok(cfg);
        }
        Err(e) => return Err(format!("{} ({e})", label(path))),
    };
    let cfg = parse(path, &text)?;
    if let Some(updated) = expanded(&text, &cfg) {
        // Failure to add a new default must not discard valid settings.
        if let Err(e) = write_atomic(path, updated.as_bytes()) {
            tracing::warn!("{}: could not add new options ({e})", label(path));
        }
    }
    Ok(cfg)
}

/// Create a bundled example only if its file does not exist.
pub fn read_or_create_text(path: &Path, initial: &str) -> Result<String, String> {
    match fs::read_to_string(path) {
        Ok(text) => Ok(text),
        Err(e) if e.kind() == io::ErrorKind::NotFound => {
            write_atomic(path, initial.as_bytes()).map_err(|e| format!("{} ({e})", label(path)))?;
            Ok(initial.to_owned())
        }
        Err(e) => Err(format!("{} ({e})", label(path))),
    }
}

pub fn read_table(path: &Path, initial: &str) -> Result<toml::Table, String> {
    parse(path, &read_or_create_text(path, initial)?)
}

/// An optional file may be missing. Other I/O failures and bad TOML must
/// propagate so reload cannot silently clear existing entries.
pub fn optional<T: DeserializeOwned>(path: &Path) -> Result<Option<T>, String> {
    match fs::read_to_string(path) {
        Ok(text) => parse(path, &text).map(Some),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(e) => Err(format!("{} ({e})", label(path))),
    }
}

/// Only regular files and directories can be part of a pack.
pub fn entries(dir: &Path) -> Result<Vec<(String, bool)>, String> {
    let folder = label(dir);
    let mut names = Vec::new();
    for entry in fs::read_dir(dir).map_err(|e| format!("{folder} ({e})"))? {
        let entry = entry.map_err(|e| format!("{folder} ({e})"))?;
        let kind = entry.file_type().map_err(|e| format!("{folder} ({e})"))?;
        if kind.is_file() || kind.is_dir() {
            let name = entry.file_name().into_string().map_err(|_| format!("{folder} (UTF-8)"))?;
            names.push((name, kind.is_dir()));
        }
    }
    names.sort();
    Ok(names)
}

/// Stage definitions in a stable order. Only hand the collection to the
/// caller when every file could be read and decoded.
pub fn definitions<T>(
    dir: &Path,
    example: &str,
    mut decode: impl FnMut(&str, toml::Table) -> Vec<T>,
) -> Result<Vec<T>, String> {
    let folder = label(dir);
    if !dir.try_exists().map_err(|e| format!("{folder} ({e})"))? {
        read_or_create_text(&dir.join("example.toml"), example)?;
    }
    let mut all = Vec::new();
    for (name, is_dir) in entries(dir)? {
        if is_dir || !name.ends_with(".toml") {
            continue;
        }
        let file = dir.join(&name);
        let rel = format!("{folder}/{name}");
        let text = fs::read_to_string(&file).map_err(|e| format!("{rel} ({e})"))?;
        let table = parse(&file, &text).map_err(|e| format!("{folder}/{e}"))?;
        all.extend(decode(&rel, table));
    }
    Ok(all)
}

/// Persist one command option. Read the current file again, so an admin's
/// edits since the last reload survive. Never repair broken TOML by guessing.
pub fn set_option<T: DeserializeOwned>(path: &Path, name: &str, value: impl Into<Value>) -> Result<(), String> {
    let text = fs::read_to_string(path).map_err(|e| format!("{} ({e})", label(path)))?;
    parse::<T>(path, &text)?;
    let mut doc = text.parse::<DocumentMut>().map_err(|_| format!("{} (TOML)", label(path)))?;
    let mut next = value.into();
    if let Some(old) = doc.get(name).and_then(Item::as_value) {
        *next.decor_mut() = old.decor().clone();
    }
    doc[name] = Item::Value(next);
    let updated = doc.to_string();
    parse::<T>(path, &updated)?;
    if updated != text {
        write_atomic(path, updated.as_bytes()).map_err(|e| format!("{} ({e})", label(path)))?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde::Deserialize;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Folder(PathBuf);
    impl Folder {
        fn new() -> Self {
            static NEXT: AtomicUsize = AtomicUsize::new(0);
            let path = std::env::temp_dir().join(format!("plugin-config-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            fs::create_dir(&path).unwrap();
            Self(path)
        }
    }
    impl Drop for Folder {
        fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); }
    }

    #[derive(Default, Serialize, Deserialize, PartialEq, Debug)]
    #[serde(default)]
    struct Config { id: String, port: u16, quiet: bool, log: Log }
    #[derive(Default, Serialize, Deserialize, PartialEq, Debug)]
    #[serde(default)]
    struct Log { blocks: bool, chat: bool }

    #[test]
    fn missing_creates_once_and_migrations_keep_edits_and_comments() {
        let dir = Folder::new();
        let path = dir.0.join("sub/config.toml");
        let first = read_config(&path, || Config { port: 42, ..Default::default() }).unwrap();
        assert_eq!(first.port, 42);
        assert_eq!(read_config(&path, Config::default).unwrap(), first);
        let text = "# เก็บไว้\nid = 'custom'\nport = 42 # port\nfuture = 12\n[log]\n# custom\nchat = true\n[other]\nx = 7\n";
        fs::write(&path, text).unwrap();
        let loaded = read_config(&path, Config::default).unwrap();
        assert!(loaded.log.chat && !loaded.log.blocks);
        let migrated = fs::read_to_string(&path).unwrap();
        for key in ["# เก็บไว้", "id = 'custom'", "port = 42 # port", "future = 12", "blocks = false", "quiet = false", "# custom", "[other]"] {
            assert!(migrated.contains(key), "{key}: {migrated}");
        }
        assert_eq!(read_config(&path, Config::default).unwrap(), loaded);
        assert_eq!(fs::read_to_string(&path).unwrap(), migrated);
        set_option::<Config>(&path, "port", 1234).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), migrated.replace("port = 42", "port = 1234"));
        assert!(set_option::<Config>(&path, "port", -1).is_err());
        assert_eq!(read_config(&path, Config::default).unwrap().port, 1234);
    }

    #[test]
    fn malformed_or_unreadable_config_is_never_replaced_or_echoed() {
        let dir = Folder::new();
        let path = dir.0.join("config.toml");
        for raw in [b"# header\nport = 'private value'\n".as_slice(), b"\xff", b"port = ["] {
            fs::write(&path, raw).unwrap();
            let err = read_config(&path, Config::default).unwrap_err();
            assert!(err.contains("config.toml") && !err.contains("private value"));
            assert!(set_option::<Config>(&path, "port", 1234).is_err());
            assert_eq!(fs::read(&path).unwrap(), raw);
        }
    }

    #[test]
    fn definitions_are_ordered_and_a_bad_file_does_not_replace_the_collection() {
        let dir = Folder::new();
        let rules = dir.0.join("rules");
        let read = || definitions(&rules, "id = 3", |_, table| vec![table["id"].as_integer().unwrap()]);
        assert_eq!(read().unwrap(), [3]);
        fs::remove_file(rules.join("example.toml")).unwrap();
        assert!(read().unwrap().is_empty());
        fs::write(rules.join("b.toml"), "id = 2").unwrap();
        fs::write(rules.join("a.toml"), "id = 1").unwrap();
        fs::write(rules.join("c.toml.bak"), "broken").unwrap();
        assert_eq!(read().unwrap(), [1, 2]);
        fs::write(rules.join("b.toml"), "id = [").unwrap();
        assert!(read().unwrap_err().contains("rules/b.toml"));
        assert_eq!(fs::read_to_string(rules.join("b.toml")).unwrap(), "id = [");
    }

    #[test]
    fn unrelated_files_and_failed_writes_are_safe() {
        let dir = Folder::new();
        let path = dir.0.join("players.json");
        fs::write(dir.0.join("players.tmp"), "old").unwrap();
        fs::write(dir.0.join("players.json.part-0"), "pending").unwrap();
        write_atomic(&path, b"new").unwrap();
        assert_eq!(fs::read(path).unwrap(), b"new");
        assert_eq!(fs::read(dir.0.join("players.tmp")).unwrap(), b"old");
        assert_eq!(fs::read(dir.0.join("players.json.part-0")).unwrap(), b"pending");
        fs::create_dir(dir.0.join("busy")).unwrap();
        assert!(write_atomic(&dir.0.join("busy"), b"nothing").is_err());
        assert!(!dir.0.join("busy.part-0").exists());
    }
}
