//! Posters on disk (no server needed).
//!
//! ```text
//! plugins/data/imagemap/
//!   index.json        {"next_id":100004,"posters":[{"name":"logo","owner":"alice","cols":2,"rows":2,
//!                      "maps":[100000,100001,100002,100003],"created":1790000000,"source":"https://…"}]}
//!   maps/<id>.bin     the 128 x 128 colour bytes of one map, row by row
//!   images/           picture files the owner uploaded, for `/imagemap file <name>`
//! ```
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::cfg::valid_name;
use crate::picture::MAP;

pub const MAP_BYTES: usize = MAP * MAP;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Poster {
    pub name: String,
    /// Lowercase name of the player who made it; empty = the console.
    #[serde(default)]
    pub owner: String,
    pub cols: u32,
    pub rows: u32,
    /// Map numbers, row by row from the top left.
    pub maps: Vec<i32>,
    #[serde(default)]
    pub created: u64,
    #[serde(default)]
    pub source: String,
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
struct Index {
    next_id: i32,
    #[serde(default)]
    posters: Vec<Poster>,
}

pub struct Store {
    dir: PathBuf,
    next_id: i32,
    pub posters: Vec<Poster>,
}

#[path = "../../common/src/atomic.rs"]
mod atomic;
#[path = "../../common/src/json.rs"]
mod json;
use atomic::write_atomic;

impl Store {
    /// A damaged index must not be replaced by an empty catalog or reuse map IDs.
    pub fn open(dir: &Path, first_id: i32) -> Result<Store, String> {
        let index: Index = json::read(&dir.join("index.json"))?.unwrap_or_default();
        let mut names = std::collections::HashSet::new();
        let mut ids = std::collections::HashSet::new();
        let mut next_id = index.next_id.max(first_id).max(0);
        for p in &index.posters {
            if !valid_name(&p.name) || !names.insert(&p.name) || !(1..=16).contains(&p.cols) || !(1..=16).contains(&p.rows)
                || p.maps.len() != (p.cols * p.rows) as usize || p.maps.iter().any(|id| *id < 0 || !ids.insert(*id))
            {
                return Err("ImageMap index.json contains an invalid poster or a repeated name or map id".into());
            }
        }
        if let Some(id) = ids.into_iter().max() { next_id = next_id.max(id.saturating_add(1)); }
        // Account for files left by a previously interrupted creation or missing index.
        match std::fs::read_dir(dir.join("maps")) {
            Ok(entries) => for entry in entries {
                let entry = entry.map_err(|e| format!("maps ({e})"))?;
                if let Some(id) = entry.file_name().to_string_lossy().strip_suffix(".bin").and_then(|s| s.parse::<i32>().ok()) {
                    next_id = next_id.max(id.saturating_add(1));
                }
            },
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(format!("maps ({e})")),
        }
        Ok(Store { dir: dir.to_path_buf(), next_id, posters: index.posters })
    }

    pub fn save(&self) -> bool {
        let index = Index { next_id: self.next_id, posters: self.posters.clone() };
        serde_json::to_vec(&index).is_ok_and(|b| write_atomic(&self.dir.join("index.json"), &b).is_ok())
    }

    fn map_path(&self, id: i32) -> PathBuf {
        self.dir.join("maps").join(format!("{id}.bin"))
    }

    pub fn images_dir(&self) -> PathBuf {
        self.dir.join("images")
    }

    /// Numbers for the maps of a new poster.
    pub fn take_ids(&mut self, count: usize) -> Vec<i32> {
        if !(1..=256).contains(&count) { return vec![]; }
        let Some(next) = self.next_id.checked_add(count as i32) else { return vec![] };
        let ids = (self.next_id..next).collect();
        self.next_id = next;
        ids
    }

    fn write_map(&self, id: i32, bytes: &[u8]) -> bool {
        use std::io::Write;
        if bytes.len() != MAP_BYTES || std::fs::create_dir_all(self.dir.join("maps")).is_err() { return false; }
        let path = self.map_path(id);
        let Ok(mut file) = std::fs::OpenOptions::new().write(true).create_new(true).open(&path) else { return false };
        let ok = file.write_all(bytes).is_ok();
        drop(file);
        if !ok { let _ = std::fs::remove_file(path); }
        ok
    }

    /// Publish only when all map files are ready. Only clean up files created here.
    pub fn create(&mut self, mut poster: Poster, maps: &[Vec<u8>]) -> Option<Poster> {
        if !valid_name(&poster.name) || self.find(&poster.name).is_some()
            || !(1..=16).contains(&poster.cols) || !(1..=16).contains(&poster.rows)
            || maps.len() != (poster.cols * poster.rows) as usize
        { return None; }
        poster.maps = self.take_ids(maps.len());
        if poster.maps.len() != maps.len() { return None; }
        let mut written = 0;
        for (id, bytes) in poster.maps.iter().zip(maps) {
            if !self.write_map(*id, bytes) { break; }
            written += 1;
        }
        if written == maps.len() && self.add(poster.clone()) {
            return Some(poster);
        }
        for id in &poster.maps[..written] { let _ = std::fs::remove_file(self.map_path(*id)); }
        None
    }

    pub fn read_map(&self, id: i32) -> Option<Vec<u8>> {
        std::fs::read(self.map_path(id)).ok().filter(|b| b.len() == MAP_BYTES)
    }

    pub fn find(&self, name: &str) -> Option<&Poster> {
        self.posters.iter().find(|p| p.name == name)
    }

    pub fn total_maps(&self) -> usize {
        self.posters.iter().map(|p| p.maps.len()).sum()
    }

    pub fn maps_of(&self, owner: &str) -> usize {
        self.posters.iter().filter(|p| p.owner == owner).map(|p| p.maps.len()).sum()
    }

    pub fn all_ids(&self) -> Vec<i32> {
        self.posters.iter().flat_map(|p| p.maps.iter().copied()).collect()
    }

    /// `wanted` if it is free, else `wanted-2`, `wanted-3`, …; with nothing wanted: `img1`, `img2`, …
    pub fn free_name(&self, wanted: Option<&str>) -> String {
        let wanted = wanted.filter(|w| valid_name(w));
        if let Some(name) = wanted && self.find(name).is_none() {
            return name.to_owned();
        }
        (if wanted.is_some() { 2u64 } else { 1 }..).map(|n| {
            if let Some(name) = wanted {
                let suffix = format!("-{n}");
                let base = &name[..name.len().min(32 - suffix.len())];
                format!("{base}{suffix}")
            } else { format!("img{n}") }
        }).find(|name| self.find(name).is_none()).expect("bounded poster count")
    }

    fn add(&mut self, poster: Poster) -> bool {
        self.posters.push(poster);
        if self.save() { return true; }
        self.posters.pop();
        false
    }

    /// Take a poster away, its map files too.
    pub fn remove(&mut self, name: &str) -> Option<Poster> {
        let at = self.posters.iter().position(|p| p.name == name)?;
        let poster = self.posters.remove(at);
        if !self.save() {
            self.posters.insert(at, poster);
            return None;
        }
        for id in &poster.maps {
            let _ = std::fs::remove_file(self.map_path(*id));
        }
        Some(poster)
    }

    pub fn rename(&mut self, old: &str, new: &str) -> bool {
        if !valid_name(new) || self.find(new).is_some() {
            return false;
        }
        let Some(at) = self.posters.iter().position(|p| p.name == old) else { return false };
        self.posters[at].name = new.to_owned();
        if self.save() { return true; }
        self.posters[at].name = old.to_owned();
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("imagemap-test-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn posters_survive_a_restart() {
        let dir = temp("restart");
        let mut s = Store::open(&dir, 100_000).unwrap();
        assert_eq!(s.free_name(None), "img1");
        let ids = s.take_ids(4);
        assert_eq!(ids, [100_000, 100_001, 100_002, 100_003]);
        for (i, id) in ids.iter().enumerate() {
            assert!(s.write_map(*id, &vec![(i as u8 + 1) * 4; MAP_BYTES]));
        }
        assert!(!s.write_map(5, &[1, 2, 3]), "a map is exactly 128 x 128 bytes");
        assert!(s.add(Poster { name: "logo".into(), owner: "alice".into(), cols: 2, rows: 2, maps: ids.clone(), created: 7, source: "https://x/y.png".into() }));
        let one = s.take_ids(1);
        s.write_map(one[0], &vec![40; MAP_BYTES]);
        s.add(Poster { name: "img1".into(), owner: String::new(), cols: 1, rows: 1, maps: one.clone(), created: 8, source: "file".into() });

        let mut back = Store::open(&dir, 100_000).unwrap();
        assert_eq!(back.posters.len(), 2);
        assert_eq!((back.total_maps(), back.maps_of("alice"), back.maps_of("bob")), (5, 4, 0));
        assert_eq!(back.read_map(100_002).unwrap()[0], 12);
        assert_eq!(back.read_map(999), None);
        assert_eq!(back.all_ids(), [100_000, 100_001, 100_002, 100_003, 100_004]);
        // Numbers go on after the ones in use; names do not repeat
        assert_eq!(back.take_ids(2), [100_005, 100_006]);
        assert_eq!((back.free_name(None), back.free_name(Some("logo")), back.free_name(Some("new")), back.free_name(Some("Bad Name"))), ("img2".into(), "logo-2".into(), "new".into(), "img2".into()));
        assert!(back.rename("logo", "banner") && !back.rename("img1", "banner") && !back.rename("nope", "x") && !back.rename("img1", "Bad Name"));
        // Deleting takes the files along
        let gone = back.remove("banner").unwrap();
        assert_eq!(gone.maps.len(), 4);
        assert!(back.read_map(100_000).is_none() && back.read_map(100_004).is_some());
        assert!(back.remove("banner").is_none());
        assert_eq!(Store::open(&dir, 100_000).unwrap().posters.len(), 1);
    }

    #[test]
    fn a_damaged_index_cannot_reuse_numbers() {
        let dir = temp("damaged");
        std::fs::write(
            dir.join("index.json"),
            r#"{"next_id":5,"posters":[
              {"name":"ok","cols":1,"rows":1,"maps":[200000]},
              {"name":"ok","cols":1,"rows":1,"maps":[200001]},
              {"name":"Bad Name","cols":1,"rows":1,"maps":[200002]},
              {"name":"shape","cols":2,"rows":2,"maps":[1,2,3]},
              {"name":"huge","cols":99,"rows":1,"maps":[]}]}"#,
        )
        .unwrap();
        assert!(Store::open(&dir, 100_000).is_err());
        std::fs::write(dir.join("index.json"), "{ nope").unwrap();
        assert!(Store::open(&dir, 100_000).is_err());
        assert_eq!(std::fs::read_to_string(dir.join("index.json")).unwrap(), "{ nope");
    }

    #[test]
    fn index_and_map_writes_commit_together() {
        let dir = temp("rollback");
        let mut s = Store::open(&dir, 100_000).unwrap();
        let template = Poster { name: "full".into(), owner: "s".into(), cols: 2, rows: 1, maps: vec![], created: 1, source: String::new() };
        let data = vec![vec![9; MAP_BYTES]; 2];
        assert!(s.write_map(100_001, &vec![3; MAP_BYTES]));
        assert!(s.create(template.clone(), &data).is_none());
        assert!(s.read_map(100_000).is_none());
        assert_eq!(s.read_map(100_001).unwrap()[0], 3);
        let orig = s.create(template.clone(), &data).unwrap();
        std::fs::rename(dir.join("index.json"), dir.join("saved.json")).unwrap();
        std::fs::create_dir(dir.join("index.json")).unwrap();
        assert!(!s.rename("full", "new"));
        assert!(s.remove("full").is_none());
        assert_eq!(s.find("full"), Some(&orig));
        assert!(s.read_map(orig.maps[0]).is_some());
        assert!(s.create(Poster { name: "other".into(), ..template }, &data).is_none());
        assert_eq!(s.total_maps(), 2);
        s.next_id = i32::MAX;
        assert!(s.take_ids(1).is_empty());
        assert_eq!(s.free_name(Some("abcdefghijklmnopqrstuvwxyz123456")), "abcdefghijklmnopqrstuvwxyz123456");
    }
}
