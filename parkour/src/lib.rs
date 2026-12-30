//! Parkour for Pumpkin. Timed courses, ordered checkpoints and personal records.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::{kit::label, travel::Spot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    timeout_seconds: u64,
    capacity: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            timeout_seconds: 900,
            capacity: 60,
        }
    }
}
#[derive(Serialize, Deserialize, Clone)]
struct Best {
    name: String,
    ms: u64,
}
#[derive(Serialize, Deserialize, Clone)]
struct Course {
    pads: Vec<Spot>,
    records: BTreeMap<String, Best>,
}
type Courses = BTreeMap<String, Course>;
fn allowed(pads: &[Spot], pad: &Spot) -> bool {
    pad.valid() && pads.len() < 66 && pads.iter().all(|s| s.world == pad.world && s != pad)
}
#[derive(Debug, PartialEq)]
enum Step {
    Next,
    Skipped,
    Finish,
    Moving,
}
impl Course {
    fn valid(&self) -> bool {
        (2..=66).contains(&self.pads.len())
            && self.pads.iter().enumerate().all(|(i, p)| allowed(&self.pads[..i], p))
            && self.records.values().all(|r| r.ms != 0)
    }
    fn progress(&self, next: usize, here: &Spot) -> Step {
        match self.pads.iter().position(|p| p == here) {
            Some(i) if i > next => Step::Skipped,
            Some(i) if i == next && i + 1 == self.pads.len() => Step::Finish,
            Some(i) if i == next => Step::Next,
            _ => Step::Moving,
        }
    }
    fn finish(&mut self, key: &str, name: String, ms: u64) -> bool {
        if ms == 0 || self.records.get(key).is_some_and(|b| b.ms <= ms) {
            return false;
        }
        self.records.insert(key.into(), Best { name, ms });
        true
    }
}
fn duration(ms: u64) -> String {
    format!("{}:{:02}.{:03}", ms / 60000, ms / 1000 % 60, ms % 1000)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn p(x: i32) -> Spot {
        Spot {
            world: "world".into(),
            x,
            y: 64,
            z: 0,
        }
    }
    #[test]
    fn courses_require_ordered_distinct_pads_in_one_dimension() {
        let mut c = Course {
            pads: vec![p(0), p(3), p(6)],
            records: BTreeMap::new(),
        };
        assert!(c.valid() && label("S1"));
        assert_eq!(c.progress(1, &p(0)), Step::Moving);
        assert_eq!(c.progress(1, &p(6)), Step::Skipped);
        assert_eq!(c.progress(1, &p(3)), Step::Next);
        assert_eq!(c.progress(2, &p(6)), Step::Finish);
        c.pads[1] = p(0);
        assert!(!c.valid());
        c.pads[1].world = "nether".into();
        assert!(!c.valid());
    }
    #[test]
    fn slower_run_does_not_overwrite_a_record() {
        let mut c = Course {
            pads: vec![p(0), p(5)],
            records: BTreeMap::new(),
        };
        assert!(c.finish("a", "A".into(), 72003));
        assert!(!c.finish("a", "A".into(), 73000));
        assert!(c.finish("a", "A".into(), 71890));
        assert_eq!(duration(c.records["a"].ms), "1:11.890");
    }
}
