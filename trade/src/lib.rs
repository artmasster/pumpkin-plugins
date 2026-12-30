//! Trade for Pumpkin. Two-player item swaps with previews and confirmation on both sides.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::stack::Plain;
use serde::{Deserialize, Serialize};
use std::collections::BTreeSet;

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    distance: u32,
    timeout_seconds: u64,
    request_cooldown_seconds: u64,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            distance: 6,
            timeout_seconds: 60,
            request_cooldown_seconds: 10,
        }
    }
}
#[derive(Clone, Debug, PartialEq)]
struct Hand {
    slot: u8,
    stack: Plain,
}
#[derive(Clone)]
struct Trade {
    number: u64,
    until: u64,
    from: String,
    to: String,
    give: Hand,
    want: Option<Hand>,
    confirmed: BTreeSet<String>,
}
impl Trade {
    fn other(&self, key: &str) -> Option<&str> {
        if self.from == key {
            Some(&self.to)
        } else if self.to == key {
            Some(&self.from)
        } else {
            None
        }
    }
    fn accept(&mut self, key: &str, held: Hand) -> bool {
        if key != self.to || self.want.is_some() || held.stack == self.give.stack {
            return false;
        }
        self.want = Some(held);
        true
    }
    fn confirm(&mut self, key: &str, number: u64, now: u64) -> Option<bool> {
        if now >= self.until || number != self.number || self.other(key).is_none() || self.want.is_none() {
            return None;
        }
        self.confirmed.insert(key.into());
        Some(self.confirmed.len() == 2)
    }
}
/// Held slots are the two destination slots, even with full inventories.
/// Compare before replacing. If the second write fails, put back the first.
#[derive(Debug, PartialEq, Eq)]
enum Write {
    Applied,
    Unchanged,
    Uncertain,
}

#[derive(Debug, PartialEq, Eq)]
enum Failure {
    Cancelled,
    Review,
}

fn exchange(mut replace: impl FnMut(usize, bool) -> Write) -> Result<(), Failure> {
    use Write::*;
    match replace(0, true) {
        Unchanged => return Err(Failure::Cancelled),
        Uncertain => return Err(Failure::Review),
        Applied => (),
    }
    match replace(1, true) {
        Applied => Ok(()),
        // Only undo the first write when we know the second slot was untouched.
        Unchanged if replace(0, false) == Applied => Err(Failure::Cancelled),
        Unchanged | Uncertain => Err(Failure::Review),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn hand(item: &str) -> Hand {
        Hand {
            slot: 0,
            stack: Plain {
                item: item.into(),
                count: 2,
            },
        }
    }
    fn request() -> Trade {
        Trade {
            number: 40,
            until: 90,
            from: "a".into(),
            to: "b".into(),
            give: hand("bone"),
            want: None,
            confirmed: BTreeSet::new(),
        }
    }
    #[test]
    fn requires_invited_player_and_two_current_confirmations() {
        let mut t = request();
        assert_eq!(t.confirm("a", 40, 1), None);
        assert!(!t.accept("a", hand("coal")));
        assert!(!t.accept("b", hand("bone")));
        assert!(t.accept("b", hand("diamond")));
        assert!(!t.accept("b", hand("coal")));
        assert_eq!(t.confirm("a", 41, 2), None);
        assert_eq!(t.confirm("c", 40, 2), None);
        assert_eq!(t.confirm("a", 40, 3), Some(false));
        assert_eq!(t.confirm("a", 40, 4), Some(false));
        assert_eq!(t.confirm("b", 40, 90), None);
        assert_eq!(t.confirm("b", 40, 89), Some(true));
    }
    #[test]
    fn rollback_and_ambiguous_failure_are_distinct() {
        for failed in [None, Some(0), Some(1)] {
            let mut changed = [false; 2];
            let ok = exchange(|idx, forward| {
                if failed == Some(idx) {
                    return Write::Unchanged;
                }
                changed[idx] = forward;
                Write::Applied
            });
            assert_eq!(ok.is_ok(), failed.is_none());
            assert_eq!(changed, [ok.is_ok(); 2])
        }
        assert_eq!(
            exchange(|idx, forward| if idx == 0 && forward {
                Write::Applied
            } else {
                Write::Unchanged
            }),
            Err(Failure::Review)
        );
    }
    #[test]
    fn never_guesses_after_an_unverifiable_write() {
        for uncertain in 0..2 {
            let mut writes = 0;
            let result = exchange(|slot, forward| {
                assert!(forward);
                writes += 1;
                if slot == uncertain {
                    Write::Uncertain
                } else {
                    Write::Applied
                }
            });
            assert_eq!(writes, uncertain + 1);
            assert_eq!(result, Err(Failure::Review));
        }
    }
}
