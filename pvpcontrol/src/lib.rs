//! PvPControl for Pumpkin. Mutual opt-in for direct player combat with cooldowns.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::kit::msg;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    combat_seconds: u64,
    switch_seconds: u64,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            combat_seconds: 20,
            switch_seconds: 5,
        }
    }
}

#[derive(Serialize, Deserialize, Default, Clone)]
struct Consent {
    enabled: bool,
    changed: u64,
}
type Settings = BTreeMap<String, Consent>;
#[derive(Default)]
struct Guard {
    players: Settings,
    combat: BTreeMap<String, u64>,
}
impl Guard {
    fn enabled(&self, key: &str) -> bool {
        self.players.get(key).is_some_and(|row| row.enabled)
    }
    fn wait(&self, key: &str, cfg: &Config, now: u64) -> u64 {
        let switch = self
            .players
            .get(key)
            .map_or(0, |v| v.changed.saturating_add(cfg.switch_seconds));
        self.combat
            .get(key)
            .copied()
            .unwrap_or(0)
            .max(switch)
            .saturating_sub(now)
    }
    fn hit(&mut self, a: &str, b: &str, now: u64, cfg: &Config) -> bool {
        if a == b {
            return true;
        }
        if !(self.enabled(a) && self.enabled(b)) {
            return false;
        }
        for id in [a, b] {
            self.combat.insert(id.into(), now + cfg.combat_seconds);
        }
        true
    }
    fn status(&self, key: &str, cfg: &Config, now: u64, th: bool) -> String {
        let mode = if self.enabled(key) {
            msg(th, "&aเปิด", "&aON")
        } else {
            msg(th, "&cปิด", "&cOFF")
        };
        let wait = self.wait(key, cfg, now);
        if wait == 0 {
            format!("PvP {mode} &7· /pvp on|off")
        } else {
            format!("PvP {mode} &7· {wait}s")
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn both_must_consent_and_only_successful_hits_lock() {
        let mut g = Guard::default();
        let cfg = Config::default();
        for (key, ok) in [("a", false), ("b", true)] {
            g.players.insert(
                key.into(),
                Consent {
                    enabled: true,
                    changed: 1,
                },
            );
            assert_eq!(g.hit("b", "a", 10, &cfg), ok);
            assert_eq!(g.wait(key, &cfg, 10), if ok { 20 } else { 0 });
        }
        assert_eq!(g.wait("a", &cfg, 12), 18);
        assert!(g.hit("a", "b", 29, &cfg));
        assert_eq!(g.wait("b", &cfg, 48), 1);
        assert_eq!(g.wait("b", &cfg, 49), 0);
    }
    #[test]
    fn cooldown_uses_saved_identity() {
        let g = Guard {
            players: Settings::from([(
                "key".into(),
                Consent {
                    enabled: false,
                    changed: 50,
                },
            )]),
            ..Default::default()
        };
        assert_eq!(g.wait("key", &Config::default(), 53), 2);
        assert!(!g.enabled("KEY"));
    }
}
