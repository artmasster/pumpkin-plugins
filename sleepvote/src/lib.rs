//! SleepVote for Pumpkin. Vote together to skip the night or clear bad weather.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    percent: usize,
    minimum: usize,
    vote_seconds: u64,
    allow_clear: bool,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            percent: 50,
            minimum: 1,
            vote_seconds: 120,
            allow_clear: true,
        }
    }
}
impl Config {
    fn required(&self, online: usize) -> usize {
        (online * self.percent).div_ceil(100).max(self.minimum)
    }
}

fn morning(time: u64) -> Option<u64> {
    let hour = time % 24000;
    (12542..23460)
        .contains(&hour)
        .then(|| time.saturating_sub(hour).saturating_add(25000))
        .filter(|t| *t <= i64::MAX as u64)
}

#[derive(Default)]
struct Ballot {
    expires: u64,
    announce_after: u64,
    voters: BTreeSet<String>,
}
impl Ballot {
    fn refresh(&mut self, now: u64, valid: bool, eligible: &BTreeSet<String>) {
        if !valid || now >= self.expires {
            self.voters.clear()
        } else {
            self.voters.retain(|v| eligible.contains(v))
        }
    }
    // Withdrawing the last vote must not allow spamming the whole server.
    fn announce_start(&mut self, now: u64) -> bool {
        if self.voters.len() != 1 || now < self.announce_after {
            return false;
        }
        self.announce_after = now.saturating_add(30).min(self.expires);
        true
    }
    fn add(&mut self, key: String, now: u64, duration: u64) -> bool {
        if self.voters.is_empty() {
            self.expires = now + duration
        }
        self.voters.insert(key)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rounds_up_and_honors_minimum() {
        let mut cfg = Config::default();
        assert_eq!(cfg.required(3), 2);
        cfg.percent = 67;
        assert_eq!(cfg.required(3), 3);
        cfg.minimum = 4;
        assert_eq!(cfg.required(1), 4);
    }
    #[test]
    fn time_keeps_day_counter() {
        assert_eq!(morning(12541), None);
        assert_eq!(morning(12542), Some(25000));
        assert_eq!(morning(4 * 24000 + 23459), Some(121000));
        assert_eq!(morning(23460), None);
    }
    #[test]
    fn cancelling_cannot_reset_the_announcement_window() {
        let mut v = Ballot::default();
        v.add("a".into(), 10, 120);
        assert!(v.announce_start(10));
        v.voters.remove("a");
        v.add("a".into(), 11, 120);
        assert!(!v.announce_start(11));
        v.voters.clear();
        v.add("b".into(), 40, 10);
        assert!(v.announce_start(40));
        assert_eq!(v.announce_after, 50);
    }
    #[test]
    fn one_vote_in_window_and_no_stale_voters() {
        let mut v = Ballot::default();
        assert!(v.add("a".into(), 10, 10));
        assert!(!v.add("a".into(), 13, 10));
        assert!(v.add("b".into(), 17, 10));
        let active = BTreeSet::from(["a".into()]);
        v.refresh(18, true, &active);
        assert_eq!(v.voters, active);
        v.refresh(20, true, &active);
        assert!(v.voters.is_empty());
        v.add("a".into(), 21, 10);
        v.refresh(22, false, &active);
        assert!(v.voters.is_empty());
    }
}
