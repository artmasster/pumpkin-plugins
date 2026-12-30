//! Menus for Pumpkin. Configurable inventory menus for links and player command shortcuts.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::kit::{label, plain_input};
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    allowed_commands: Vec<String>,
    menus: Vec<Menu>,
}
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Menu {
    id: String,
    title: String,
    #[serde(default)]
    title_en: String,
    rows: u8,
    buttons: Vec<Button>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
struct Button {
    slot: u8,
    item: String,
    title: String,
    #[serde(default)]
    title_en: String,
    #[serde(default)]
    command: String,
    #[serde(default)]
    url: String,
    #[serde(default)]
    permission: String,
}
impl Default for Config {
    fn default() -> Self {
        let b = |slot, item: &str, th: &str, en: &str, command: &str, url: &str| Button {
            slot,
            item: format!("minecraft:{item}"),
            title: th.into(),
            title_en: en.into(),
            command: command.into(),
            url: url.into(),
            permission: String::new(),
        };
        Self {
            language: "th".into(),
            allowed_commands: vec!["list".into(), "help".into()],
            menus: vec![Menu {
                id: "main".into(),
                title: "เมนูเซิร์ฟเวอร์".into(),
                title_en: "Server menu".into(),
                rows: 1,
                buttons: vec![
                    b(2, "player_head", "ผู้เล่นออนไลน์", "Players online", "list", ""),
                    b(4, "book", "คำสั่งในเกม", "Commands", "help", ""),
                    b(
                        6,
                        "compass",
                        "เว็บไซต์ Minecraft",
                        "Minecraft website",
                        "",
                        "https://www.minecraft.net/",
                    ),
                ],
            }],
        }
    }
}
use mcsv_common::kit::valid_url;
fn valid_root(root: &str) -> bool {
    label(root)
        && root
            .bytes()
            .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        && !matches!(
            root,
            "menus"
                | "menu"
                | "sudo"
                | "execute"
                | "op"
                | "deop"
                | "stop"
                | "login"
                | "l"
                | "logout"
                | "reg"
                | "register"
                | "auth"
                | "authme"
                | "changepassword"
                | "changepw"
                | "unregister"
                | "trade"
                | "vault"
                | "vaults"
                | "pv"
                | "report"
                | "reports"
                | "redeem"
                | "vote"
                | "voting"
                | "pvp"
                | "pvpcontrol"
                | "poll"
                | "polls"
        )
}
fn captions(title: &str, en: &str) -> bool {
    plain_input(title, 52) && (en.is_empty() || plain_input(en, 52))
}
fn translated<'a>(title: &'a str, en: &'a str, th: bool) -> &'a str {
    if th || en.is_empty() { title } else { en }
}
impl Button {
    fn valid(&self, allowed: &[String]) -> bool {
        let item = self.item.strip_prefix("minecraft:").unwrap_or(&self.item);
        if item.is_empty()
            || item == "air"
            || item.len() > 70
            || !item
                .bytes()
                .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'_')
        {
            return false;
        }
        if self.permission.len() > 96
            || !self
                .permission
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b".:_-".contains(&b))
            || !captions(&self.title, &self.title_en)
        {
            return false;
        }
        if self.command.is_empty() {
            return valid_url(&self.url);
        }
        let mut words = self.command.split_whitespace();
        let Some(root) = words.next() else { return false };
        self.url.is_empty()
            && self.command.trim() == self.command
            && self.command.len() <= 160
            && !self.command.chars().any(char::is_control)
            && valid_root(root)
            && allowed.iter().any(|s| s == root)
            && words.all(label)
    }
}
impl Config {
    fn valid(&self) -> bool {
        let mut ids = BTreeSet::new();
        !self.menus.is_empty()
            && self.menus.len() <= 36
            && self.allowed_commands.iter().all(|v| valid_root(v))
            && self.menus.iter().all(|m| {
                let mut slots = BTreeSet::new();
                (1..=6).contains(&m.rows)
                    && label(&m.id)
                    && ids.insert(m.id.as_str())
                    && m.id != "list"
                    && m.id != "version"
                    && m.id != "reload"
                    && captions(&m.title, &m.title_en)
                    && !m.buttons.is_empty()
                    && m.buttons
                        .iter()
                        .all(|b| b.slot < 9 * m.rows && slots.insert(b.slot) && b.valid(&self.allowed_commands))
            })
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_ambiguous_and_unsafe_actions() {
        let cfg = Config::default();
        assert!(cfg.valid());
        let mut b = cfg.menus[0].buttons[0].clone();
        for command in [
            "/list",
            "list\nop bad",
            "hello",
            "menu",
            "list @a",
            "help @s",
            "op x",
            "list;stop",
            "execute as",
            "sudo a",
            "list:op",
            "login l",
        ] {
            b.command = command.into();
            assert!(!b.valid(&cfg.allowed_commands))
        }
        for url in [
            "https://",
            "javascript:foo",
            "http://example.org",
            "https://a@b.net",
            "https://x..y",
            "https://example.net\\a",
            "https://a.b\n",
        ] {
            assert!(!valid_url(url))
        }
        b.command = "help".into();
        b.url = "https://example.org".into();
        assert!(!b.valid(&cfg.allowed_commands));
    }
    #[test]
    fn rejects_duplicate_slots_and_bad_geometry() {
        let mut cfg = Config::default();
        cfg.menus[0].buttons[0].slot = 6;
        assert!(!cfg.valid());
        cfg.menus[0].buttons[0].slot = 9;
        assert!(!cfg.valid());
        cfg.menus[0].rows = 2;
        assert!(cfg.valid());
        assert_eq!(translated("คู่มือ", "Help", false), "Help");
    }
}
