//! Voting for Pumpkin. Vote links, confirmed server votes, rewards and rankings.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::{kit, payouts::Payouts};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

mod protocol;
#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    port: u16,
    sites: Vec<Site>,
}
#[derive(Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Site {
    id: String,
    service: String,
    url: String,
    enabled: bool,
    token: String,
    coins: u32,
    cooldown_seconds: u64,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            port: 0,
            sites: vec![Site {
                id: "main".into(),
                service: "Example".into(),
                url: "https://example.org/vote".into(),
                enabled: false,
                token: String::new(),
                coins: 0,
                cooldown_seconds: 3600,
            }],
        }
    }
}
impl Config {
    fn valid(&self) -> bool {
        let mut names = BTreeSet::new();
        let mut ids = BTreeSet::new();
        self.sites.len() <= 32
            && (self.port == 0 || self.port >= 1024 && self.sites.iter().any(|s| s.enabled && !s.token.is_empty()))
            && self.sites.iter().all(|s| {
                kit::label(&s.id)
                    && s.id == s.id.to_ascii_lowercase()
                    && ids.insert(&s.id)
                    && kit::plain_input(&s.service, 64)
                    && names.insert(s.service.to_ascii_lowercase())
                    && kit::valid_url(&s.url)
                    && s.coins <= 1_000_000
                    && s.cooldown_seconds <= 604800
                    && (s.token.is_empty()
                        || (16..=256).contains(&s.token.len()) && s.token.bytes().all(|b| b.is_ascii_graphic()))
            })
    }
    fn by_id(&self, id: &str) -> Option<&Site> {
        self.sites.iter().find(|s| s.enabled && s.id.eq_ignore_ascii_case(id))
    }
}
fn username(name: &str) -> bool {
    (1..=16).contains(&name.len()) && name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
}
fn reference(id: &str) -> bool {
    (1..=80).contains(&id.len()) && id.bytes().all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}
fn name_account(name: &str) -> String {
    format!("name/{}", name.to_ascii_lowercase())
}

#[derive(Clone, Serialize, Deserialize, Default)]
struct Tally {
    name: String,
    total: u64,
    last: BTreeMap<String, u64>,
}
#[derive(Clone, Serialize, Deserialize, Default)]
struct Book {
    tally: BTreeMap<String, Tally>,
    events: BTreeMap<String, u64>,
    coins: BTreeMap<String, u32>,
    payouts: Payouts,
}
struct Credit {
    site: String,
    name: String,
    uuid: Option<String>,
    event: String,
}
#[derive(PartialEq, Debug)]
enum Refused {
    Duplicate,
    Cooldown,
    Limit,
}
impl Book {
    fn valid(&self) -> bool {
        self.events.len() <= 50000
            && self
                .tally
                .iter()
                .all(|(id, row)| username(&row.name) && *id == row.name.to_ascii_lowercase() && row.total > 0)
            && self.coins.values().all(|n| *n > 0)
            && self.payouts.valid()
    }
    fn votes(&self, name: &str) -> u64 {
        self.tally.get(&name.to_ascii_lowercase()).map_or(0, |row| row.total)
    }
    fn credit(&mut self, site: &Site, c: &Credit, now: u64) -> Result<(), Refused> {
        let key = c.name.to_ascii_lowercase();
        let event = format!("{}/{}", site.id, c.event);
        let latest = self.tally.get(&key);
        if self.events.get(&event).is_some_and(|until| *until > now) {
            return Err(Refused::Duplicate);
        }
        if latest
            .and_then(|row| row.last.get(&site.id))
            .is_some_and(|last| now.saturating_sub(*last) < site.cooldown_seconds)
        {
            return Err(Refused::Cooldown);
        }
        // Protocol timestamps are signed and accepted for only five minutes.
        // Retain console event IDs for 90 days. Never evict a live ID for space.
        self.events.retain(|_, until| *until > now);
        if self.events.len() >= 50000 {
            return Err(Refused::Limit);
        }
        let total = self.votes(&c.name).checked_add(1).ok_or(Refused::Limit)?;
        if site.coins > 0 {
            let id = c.uuid.clone().unwrap_or_else(|| name_account(&c.name));
            let balance = self
                .coins
                .get(&id)
                .copied()
                .unwrap_or(0)
                .checked_add(site.coins)
                .ok_or(Refused::Limit)?;
            self.coins.insert(id, balance);
        }
        let row = self.tally.entry(key).or_default();
        row.name = c.name.clone();
        row.total = total;
        row.last.insert(site.id.clone(), now);
        self.events
            .insert(event, now + if c.event.starts_with("net/") { 900 } else { 90 * 86400 });
        Ok(())
    }
    fn reserve(&mut self, key: &str, name: &str, now: u64) -> Option<u32> {
        let account = name_account(name);
        let due = self
            .coins
            .get(key)
            .copied()
            .unwrap_or(0)
            .checked_add(self.coins.get(&account).copied().unwrap_or(0))?;
        if due == 0 || !self.payouts.reserve(key, due, now) {
            return None;
        }
        self.coins.remove(key);
        self.coins.remove(&account);
        Some(due)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> (Site, Credit) {
        let mut s = Config::default().sites.remove(0);
        s.enabled = true;
        s.coins = 10;
        let c = Credit {
            site: s.id.clone(),
            name: "Player".into(),
            uuid: None,
            event: "console/123".into(),
        };
        (s, c)
    }
    #[test]
    fn deduplicates_across_restarts_and_observes_each_site_window() {
        let mut book = Book::default();
        let (s, mut c) = sample();
        book.credit(&s, &c, 1).unwrap();
        let mut book: Book = serde_json::from_str(&serde_json::to_string(&book).unwrap()).unwrap();
        assert_eq!(book.credit(&s, &c, 5000), Err(Refused::Duplicate));
        c.event = "console/456".into();
        c.name = "PLAYER".into();
        assert_eq!(book.credit(&s, &c, 3600), Err(Refused::Cooldown));
        book.credit(&s, &c, 3601).unwrap();
        assert_eq!(book.votes("player"), 2);
        assert_eq!(book.reserve("key", "Player", 5000), Some(20));
        assert_eq!(book.reserve("key", "Player", 5001), None)
    }
    #[test]
    fn respects_signed_uuid_and_keeps_unpaid_rewards_separate() {
        let (s, mut c) = sample();
        c.uuid = Some("uid".into());
        let mut b = Book::default();
        b.credit(&s, &c, 1).unwrap();
        assert_eq!(b.reserve("other", "Player", 2), None);
        assert_eq!(b.reserve("uid", "NewName", 2), Some(10));
        c.event = "net/123".into();
        b.credit(&s, &c, 4000).unwrap();
        assert_eq!(b.reserve("uid", "Player", 4001), None);
        assert_eq!(b.coins["uid"], 10);
        assert_eq!(b.payouts.due("uid"), 10)
    }
    #[test]
    fn no_listener_without_a_usable_site() {
        let mut cfg = Config::default();
        assert!(cfg.valid());
        cfg.port = 8192;
        assert!(!cfg.valid());
        cfg.sites[0].enabled = true;
        assert!(!cfg.valid());
        cfg.sites[0].token = "abcdefghijklmnopqrst".into();
        assert!(cfg.valid());
        assert!(!username("x y") && !reference("id\nfoo"))
    }
}
