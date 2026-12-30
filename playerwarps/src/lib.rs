//! PlayerWarps for Pumpkin. Public player destinations with ownership, favourites and safe arrivals.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::{
    kit::{label, msg},
    travel::Spot,
};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    limit: usize,
    cooldown_seconds: u64,
    warmup_seconds: u64,
    capacity: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            limit: 3,
            cooldown_seconds: 10,
            warmup_seconds: 2,
            capacity: 1000,
        }
    }
}
#[derive(Clone, Serialize, Deserialize, PartialEq)]
struct Warp {
    owner: String,
    name: String,
    spot: Spot,
}
#[derive(Default, Clone, Serialize, Deserialize)]
struct Directory {
    places: BTreeMap<String, Warp>,
    favorites: BTreeMap<String, BTreeSet<String>>,
}
impl Directory {
    fn create(&mut self, name: &str, warp: Warp, cfg: &Config, th: bool) -> Result<(), String> {
        if !label(name) || !warp.spot.valid() {
            return Err(msg(th, "ชื่อไม่ถูกต้อง", "Invalid name."));
        }
        if self.places.contains_key(name) {
            return Err(msg(th, "ชื่อวาร์ปซ้ำ", "Name already in use."));
        }
        if self.places.len() >= cfg.capacity
            || self.places.values().filter(|w| w.owner == warp.owner).count() >= cfg.limit
        {
            return Err(msg(th, "ถึงขีดจำกัดจุดวาร์ป", "Warp limit reached."));
        }
        self.places.insert(name.into(), warp);
        Ok(())
    }
    fn remove(&mut self, name: &str, owner: Option<&str>) -> bool {
        if self
            .places
            .get(name)
            .is_none_or(|place| owner.is_some_and(|key| key != place.owner))
        {
            return false;
        }
        self.places.remove(name);
        self.favorites.retain(|_, names| {
            names.remove(name);
            !names.is_empty()
        });
        true
    }
    fn favorite(&mut self, key: String, name: &str) -> Option<bool> {
        self.places.get(name)?;
        let set = self.favorites.entry(key).or_default();
        if set.remove(name) {
            Some(false)
        } else if set.len() >= 50 {
            None
        } else {
            set.insert(name.into());
            Some(true)
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Warp {
        Warp {
            owner: "id".into(),
            name: "user".into(),
            spot: Spot {
                world: "overworld".into(),
                x: 0,
                y: 1,
                z: 0,
            },
        }
    }
    #[test]
    fn uuid_not_display_name_controls_deletion() {
        let mut d = Directory::default();
        let cfg = Config {
            limit: 1,
            ..Config::default()
        };
        d.create("a", sample(), &cfg, false).unwrap();
        assert!(d.create("b", sample(), &cfg, false).is_err());
        assert!(!d.remove("a", Some("user")));
        assert_eq!(d.favorite("b".into(), "a"), Some(true));
        assert!(d.remove("a", Some("id")));
        assert!(d.favorites.is_empty());
        assert_eq!(d.favorite("b".into(), "a"), None);
    }
    #[test]
    fn no_silent_replacement() {
        let mut d = Directory::default();
        d.create("a", sample(), &Config::default(), false).unwrap();
        assert!(d.create("a", sample(), &Config::default(), false).is_err());
        assert!(d.remove("a", None));
    }
}
