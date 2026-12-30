//! Redeem for Pumpkin. Limited-use promotional codes and a durable reward ledger.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::{kit::label, payouts::Payouts};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    cooldown_seconds: u64,
    campaigns: Vec<Campaign>,
}
#[derive(Serialize, Deserialize, Clone)]
#[serde(rename_all = "kebab-case", deny_unknown_fields)]
struct Campaign {
    id: String,
    code: String,
    enabled: bool,
    limit: usize,
    per_player: u16,
    until: u64,
    points: u32,
    coins: u32,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            cooldown_seconds: 2,
            campaigns: vec![Campaign {
                id: "launch".into(),
                code: "CHANGE-ME".into(),
                enabled: false,
                limit: 100,
                per_player: 1,
                until: 0,
                points: 10,
                coins: 0,
            }],
        }
    }
}
fn valid_code(code: &str) -> bool {
    (4..=48).contains(&code.len())
        && code
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
        && !matches!(
            code.to_ascii_lowercase().as_str(),
            "help" | "status" | "claim" | "reload" | "version"
        )
}
impl Config {
    fn valid(&self) -> bool {
        let mut ids = BTreeSet::new();
        let mut codes = BTreeSet::new();
        (1..=60).contains(&self.cooldown_seconds)
            && self.campaigns.len() <= 256
            && self.campaigns.iter().all(|c| {
                label(&c.id)
                    && valid_code(&c.code)
                    && ids.insert(c.id.to_ascii_lowercase())
                    && codes.insert(c.code.to_ascii_uppercase())
                    && (!c.enabled || !c.code.eq_ignore_ascii_case("CHANGE-ME"))
                    && (1..=100000).contains(&c.limit)
                    && c.per_player > 0
                    && usize::from(c.per_player) <= c.limit
                    && (c.points != 0 || c.coins != 0)
                    && c.points <= 1_000_000
                    && c.coins <= 1_000_000_000
            })
    }
}
#[derive(Default, Clone, Serialize, Deserialize)]
struct Book {
    uses: BTreeMap<String, BTreeMap<String, u16>>,
    points: BTreeMap<String, u64>,
    payouts: Payouts,
}
#[derive(Debug, PartialEq)]
enum Denied {
    Expired,
    Exhausted,
    Already,
    Pending,
    Overflow,
}
impl Book {
    fn used(&self, id: &str) -> usize {
        self.uses
            .get(&id.to_ascii_lowercase())
            .map_or(0, |rows| rows.values().map(|n| usize::from(*n)).sum())
    }
    fn apply(&mut self, c: &Campaign, key: &str, now: u64) -> Result<(), Denied> {
        if !c.enabled || c.until != 0 && now >= c.until {
            return Err(Denied::Expired);
        }
        if self.used(&c.id) >= c.limit {
            return Err(Denied::Exhausted);
        }
        let id = c.id.to_ascii_lowercase();
        let n = self.uses.get(&id).and_then(|rows| rows.get(key)).copied().unwrap_or(0);
        if n >= c.per_player {
            return Err(Denied::Already);
        }
        let points = self
            .points
            .get(key)
            .copied()
            .unwrap_or(0)
            .checked_add(u64::from(c.points))
            .ok_or(Denied::Overflow)?;
        if !self.payouts.reserve(key, c.coins, now) {
            return Err(Denied::Pending);
        }
        self.uses.entry(id).or_default().insert(key.to_owned(), n + 1);
        self.points.insert(key.to_owned(), points);
        Ok(())
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn defaults_never_issue_a_public_reward() {
        let mut cfg = Config::default();
        assert!(cfg.valid());
        let mut b = Book::default();
        assert_eq!(b.apply(&cfg.campaigns[0], "A", 1), Err(Denied::Expired));
        cfg.campaigns[0].enabled = true;
        assert!(!cfg.valid());
        cfg.campaigns[0].code = "hello_1".into();
        assert!(cfg.valid());
        cfg.campaigns.push(cfg.campaigns[0].clone());
        cfg.campaigns[1].id = "other".into();
        cfg.campaigns[1].code = "HELLO_1".into();
        assert!(!cfg.valid());
    }
    #[test]
    fn changing_code_preserves_limits_and_no_raw_code_in_state() {
        let mut c = Config::default().campaigns.remove(0);
        c.enabled = true;
        c.limit = 2;
        c.code = "SAMPLE".into();
        c.until = 200;
        let mut b = Book::default();
        assert_eq!(b.apply(&c, "a", 200), Err(Denied::Expired));
        b.apply(&c, "a", 5).unwrap();
        let json = serde_json::to_string(&b).unwrap();
        assert!(!json.contains("SAMPLE"));
        let mut b: Book = serde_json::from_str(&json).unwrap();
        c.id = "LAUNCH".into();
        c.code = "REPLACED".into();
        assert_eq!(b.apply(&c, "a", 6), Err(Denied::Already));
        b.apply(&c, "b", 6).unwrap();
        assert_eq!(b.apply(&c, "c", 6), Err(Denied::Exhausted));
        assert_eq!(b.points["a"], 10)
    }
    #[test]
    fn pending_money_does_not_consume_second_code() {
        let mut c = Config::default().campaigns.remove(0);
        c.enabled = true;
        c.coins = 10;
        c.per_player = 2;
        let mut b = Book::default();
        b.apply(&c, "a", 1).unwrap();
        assert_eq!(b.apply(&c, "a", 2), Err(Denied::Pending));
        assert_eq!(b.used(&c.id), 1);
        assert_eq!(b.payouts.due("a"), 10)
    }
}
