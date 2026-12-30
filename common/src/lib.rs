//! Shared helpers for MCSV Pumpkin plugins: messages, senders, arguments,
//! config files and command suggestions.
#[cfg(feature = "http")]
pub mod http;
pub mod deeds;
pub mod files;
pub mod game;
pub mod inventory;
pub mod items;
pub mod kit;
mod json;
pub mod names;
pub mod particles;
pub mod payouts;
pub mod sha1;
pub mod stack;
pub mod tables;
pub mod travel;

use std::path::PathBuf;
use std::collections::BTreeSet;
use std::sync::Mutex;
use std::sync::OnceLock;

use pumpkin_plugin_api::command::{
    Arg, CommandSender, CommandSuggestion, CommandSuggestions, ConsumedArgs, SuggestionRequest,
};
use pumpkin_plugin_api::command_wit::CommandSenderType;
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::text::TextComponent;
use serde::Serialize;
use serde::de::DeserializeOwned;

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Remember the plugin data folder (call once in `on_load`).
pub fn init_data_dir(path: String) {
    if DATA_DIR.set(PathBuf::from(path)).is_ok() {
        // A crash can skip on_unload. Clear the previous run before validation,
        // so a failed startup cannot look healthy to the control panel.
        mark_stopped();
    }
}

/// Path inside the plugin data folder.
pub fn data_path(rel: &str) -> PathBuf {
    DATA_DIR.get().cloned().unwrap_or_else(|| PathBuf::from(".")).join(rel)
}

/// Text with `&` color codes (`&a`, `&l`, `&#rrggbb` is not supported by Pumpkin legacy parsing).
pub fn color(text: &str) -> TextComponent {
    TextComponent::from_legacy_string_with_code(text, '&')
}

/// Send a colored message to any command sender.
pub fn reply(sender: &CommandSender, text: &str) {
    sender.send_message(color(text));
}

/// Send a colored chat message to a player.
pub fn tell(player: &Player, text: &str) {
    player.send_system_message(color(text), false);
}

/// Send a colored action-bar message to a player.
pub fn action_bar(player: &Player, text: &str) {
    player.send_system_message(color(text), true);
}

/// The player behind a sender, if any.
pub fn sender_player(sender: &CommandSender) -> Option<Player> {
    match sender.get_command_sender_type() {
        CommandSenderType::Player(p) => Some(p),
        _ => None,
    }
}

/// Stable key for per-sender state ("console" for non-players).
pub fn sender_key(sender: &CommandSender) -> String {
    match sender_player(sender) {
        Some(p) => p.get_name(),
        None => "console".into(),
    }
}

/// Console, RCON and command blocks pass; players need the node (ops get defaults).
pub fn has_perm(sender: &CommandSender, node: &str) -> bool {
    match sender_player(sender) {
        Some(p) => p.has_permission(node),
        None => true,
    }
}

/// Split the greedy `args` argument of a command into words.
pub fn words(args: &ConsumedArgs, key: &str) -> Vec<String> {
    match args.get_value(key) {
        Arg::Simple(s) | Arg::Msg(s) => s.split_whitespace().map(str::to_owned).collect(),
        _ => Vec::new(),
    }
}

/// Suggest values for the last word of a greedy argument.
pub fn suggest_last(request: &SuggestionRequest, candidates: &[String]) -> CommandSuggestions {
    let remaining = request.remaining.as_str();
    let last_start = remaining.rfind(' ').map_or(0, |i| i + 1);
    let last = &remaining[last_start..];
    let lower = last.to_lowercase();
    let values = candidates
        .iter()
        .filter(|c| c.to_lowercase().starts_with(&lower))
        .map(|c| CommandSuggestion { value: c.clone(), tooltip: None })
        .collect();
    CommandSuggestions {
        start: request.start + last_start as u32,
        length: last.len() as u32,
        values,
    }
}

/// Number of whole words already typed before the word being completed.
pub fn typed_words(request: &SuggestionRequest) -> Vec<String> {
    let remaining = request.remaining.as_str();
    match remaining.rfind(' ') {
        Some(i) => remaining[..i].split_whitespace().map(str::to_owned).collect(),
        None => Vec::new(),
    }
}

/// Initial startup can use defaults without destroying a malformed file.
/// A reload must call try_config first and leave the live settings alone on error.
pub fn load_config<T: Serialize + DeserializeOwned + Default>(rel: &str) -> T {
    try_config(rel).unwrap_or_else(|e| {
        tracing::warn!("{e}: using defaults in memory, file unchanged");
        T::default()
    })
}

pub fn try_config<T: Serialize + DeserializeOwned + Default>(rel: &str) -> Result<T, String> {
    files::read_config(&data_path(rel), T::default)
}

pub fn save_error(th: bool) -> String {
    if th {
        "&cบันทึกไม่สำเร็จ ยังใช้ข้อมูลเดิมอยู่ กรุณาลองอีกครั้ง".to_owned()
    } else {
        "&cSave failed. Previous data is unchanged. Please try again.".to_owned()
    }
}

pub fn reload_error(th: bool, error: &str) -> String {
    if th {
        format!("&cอ่าน {error} ไม่ได้ ยังใช้ค่าเดิมอยู่ กรุณาแก้ไฟล์แล้วโหลดใหม่")
    } else {
        format!("&cCould not read {error}. Previous settings are still active. Fix the file and reload.")
    }
}

pub fn reload_config<T: Serialize + DeserializeOwned + Default>(th: bool) -> Result<T, String> {
    try_config("config.toml").map_err(|e| reload_error(th, &e))
}

pub fn reload_or_reply<T: Serialize + DeserializeOwned + Default>(sender: &CommandSender, th: bool) -> Option<T> {
    match reload_config(th) {
        Ok(cfg) => Some(cfg),
        Err(error) => {
            reply(sender, &error);
            None
        }
    }
}

/// One plain line in the server console (`[plugin] <message>`, without tracing's source fields).
pub fn log_info(message: &str) {
    pumpkin_plugin_api::logging::log(pumpkin_plugin_api::logging::LogLevel::Info, message);
}

/// Strip `&x` color codes for console logs.
pub fn plain(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let mut it = text.chars().peekable();
    while let Some(c) = it.next() {
        if c == '&' && it.peek().is_some_and(|n| n.is_ascii_alphanumeric()) {
            it.next();
        } else {
            out.push(c);
        }
    }
    out
}

// A fallback for optional data must never be saved over unreadable state.
// Keep the original until a successful read, even on unload or a periodic save.
static UNREADABLE: Mutex<BTreeSet<PathBuf>> = Mutex::new(BTreeSet::new());

pub fn try_json<T: DeserializeOwned>(rel: &str) -> Result<Option<T>, String> {
    let path = data_path(rel);
    let result = json::read(&path);
    let mut blocked = UNREADABLE.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if let Err(error) = &result {
        if blocked.insert(path) {
            tracing::error!("Could not read {error}. Writes to this file are suspended until it is read successfully.");
        }
    } else {
        blocked.remove(&path);
    }
    result
}

/// A new server starts with empty state. A broken save is a load error.
pub fn load_state<T: DeserializeOwned + Default>(rel: &str) -> Result<T, String> {
    Ok(try_json(rel)?.unwrap_or_default())
}

pub fn load_json<T: DeserializeOwned>(rel: &str) -> Option<T> {
    try_json(rel).ok().flatten()
}

pub fn save_json<T: Serialize>(rel: &str, value: &T) -> bool {
    let path = data_path(rel);
    if UNREADABLE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(&path) {
        return false;
    }
    let result = serde_json::to_vec_pretty(value)
        .map_err(std::io::Error::other)
        .and_then(|bytes| files::write_atomic(&path, &bytes));
    if let Err(e) = result {
        tracing::error!("Could not save {rel} ({e})");
        return false;
    }
    true
}

pub fn remove_file(rel: &str) {
    let path = data_path(rel);
    if UNREADABLE.lock().unwrap_or_else(std::sync::PoisonError::into_inner).contains(&path) {
        return;
    }
    if let Err(e) = std::fs::remove_file(path) && e.kind() != std::io::ErrorKind::NotFound {
        tracing::warn!("Could not remove {rel} ({e})");
    }
}

#[cfg(test)]
#[test]
fn invalid_state_does_not_become_a_fresh_world_on_autosave() {
    let path = std::env::temp_dir().join(format!("mcsv-test-state-{}.json", std::process::id()));
    let rel = path.to_str().unwrap();
    let file = std::fs::File::create_new(&path).unwrap();
    drop(file);
    std::fs::write(&path, "[42,").unwrap();
    assert!(load_state::<Vec<u32>>(rel).is_err());
    assert!(!save_json(rel, &Vec::<u32>::new()));
    remove_file(rel);
    assert_eq!(std::fs::read_to_string(&path).unwrap(), "[42,");
    std::fs::write(&path, "[42]").unwrap();
    assert_eq!(load_state::<Vec<u32>>(rel).unwrap(), vec![42]);
    assert!(save_json(rel, &[7]));
    assert_eq!(load_state::<Vec<u32>>(rel).unwrap(), vec![7]);
    remove_file(rel);
    assert_eq!(load_state::<Vec<u32>>(rel).unwrap(), Vec::<u32>::new());
}

/// The panel shows a plugin as running while `status.json` is in its data folder with a load time
/// after its file was installed (API `pumpkin_plugins::Running`): call at the end of `on_load`.
pub fn mark_running(version: &str) {
    save_json("status.json", &serde_json::json!({ "version": version, "loaded_at": now_secs() }));
}

/// The plugin is no longer running: call in `on_unload`.
pub fn mark_stopped() {
    remove_file("status.json");
}

/// Seconds since the Unix epoch.
pub fn now_secs() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs())
}

/// Where the Login plugin marks a player it is still waiting on: custom data `login` /
/// `pending_until` (epoch seconds). A time, not a flag, so a stale mark ends by itself.
pub const LOGIN_NS: &str = "login";
pub const LOGIN_KEY: &str = "pending_until";

/// True while Login (login for offline-mode servers) is still waiting for this player's password.
/// Plugins skip chat, logging and scripts for such a player: Pumpkin runs handlers in plugin load
/// order, so a handler can run before Login's own handler has cancelled the event.
pub fn awaiting_login(player: &Player) -> bool {
    use pumpkin_plugin_api::persistent_data::PersistentDataHolder;
    player.get_long(LOGIN_NS, LOGIN_KEY).is_some_and(|until| until > now_secs() as i64)
}

/// Prefix and suffix the Perms plugin (permissions) gives this player, when it has any.
/// `None` when Perms is not installed or has nothing for the player: use your own.
/// Read it when you need it, not once at join: Perms's join handler may run after yours.
pub fn perms_decor(player: &Player) -> Option<(String, String)> {
    use pumpkin_plugin_api::persistent_data::PersistentDataHolder;
    let prefix = player.get_string("perms", "prefix")?;
    let suffix = player.get_string("perms", "suffix").unwrap_or_default();
    (!prefix.is_empty() || !suffix.is_empty()).then_some((prefix, suffix))
}

/// Send a JSON message to another plugin and get its JSON answer.
/// `None` when that plugin is not installed, refused, or answered something unreadable.
/// The call is synchronous: the other plugin's handler runs before this returns.
pub fn ipc(recipient: &str, message: &serde_json::Value) -> Option<serde_json::Value> {
    let bytes = serde_json::to_vec(message).ok()?;
    match pumpkin_plugin_api::ipc::send_ipc_message(recipient, &bytes) {
        Ok(Ok(answer)) => serde_json::from_slice(&answer).ok(),
        _ => None,
    }
}

/// Fill `%placeholders%` (`%player_name%`, `%basics_balance%`, …) through the Placeholders plugin.
/// `player` is the name of the player the text is for, if any. The texts come back as they are
/// when there are no placeholders, when Placeholders is not installed, or when it is busy.
pub fn placeholders_many(texts: &[String], player: Option<&str>) -> Vec<String> {
    if texts.len() > 64 {
        return texts.chunks(64).flat_map(|batch| placeholders_many(batch, player)).collect();
    }
    if !texts.iter().any(|t| t.contains('%') || (t.contains('{') && t.contains('_') && t.contains('}'))) {
        return texts.to_vec();
    }
    let answer = ipc("placeholders", &serde_json::json!({ "kind": "parse_many", "texts": texts, "player": player }));
    let filled: Option<Vec<String>> = answer.and_then(|v| v.get("texts")?.as_array().map(|a| a.iter().map(|t| t.as_str().unwrap_or("").to_owned()).collect()));
    match filled {
        Some(out) if out.len() == texts.len() => out,
        _ => texts.to_vec(),
    }
}

/// One text through [`placeholders_many`].
pub fn placeholders(text: &str, player: Option<&str>) -> String {
    placeholders_many(&[text.to_owned()], player).pop().unwrap_or_else(|| text.to_owned())
}

/// `h:mm:ss`
pub fn hms(secs: u64) -> String {
    format!("{}:{:02}:{:02}", secs / 3600, secs / 60 % 60, secs % 60)
}

/// The text of a stack as [`items`] writes it (its name and, when it has any, its data), at
/// most `max` characters before its data is dropped. `None` for nothing or air.
pub fn item_text(stack: &pumpkin_plugin_api::ItemStack, max: usize) -> Option<String> {
    let name = stack.get_registry_key();
    let name = name.strip_prefix("minecraft:").unwrap_or(&name);
    if name.is_empty() || name == "air" {
        return None;
    }
    let parts: Vec<(u16, Vec<u8>)> = stack.get_components().into_iter().map(|c| (c.component as u16, c.value)).collect();
    Some(items::encode(name, &parts, max))
}

/// The component with that number, for numbers this server's API has.
fn component(id: u16) -> Option<pumpkin_plugin_api::data_components::DataComponent> {
    use pumpkin_plugin_api::data_components::DataComponent;
    // Numbers come from our own files; the list only ever grows at its end
    (id <= DataComponent::CushionColor as u16).then(|| unsafe { DataComponent::_lift(id as u8) })
}

/// A stack of `count` of an item [`items`] described. `None` when this server has no such item.
pub fn make_stack(item: &items::Item, count: u8) -> Option<pumpkin_plugin_api::ItemStack> {
    if item.lossy || count == 0 { return None; }
    let stack = pumpkin_plugin_api::ItemStack::new(&format!("minecraft:{}", item.name), count);
    if stack.get_registry_key().trim_start_matches("minecraft:") != item.name || stack.get_count() == 0 {
        return None;
    }
    for (id, value) in &item.parts {
        stack.set_component(component(*id)?, value);
    }
    Some(stack)
}
