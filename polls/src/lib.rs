//! Polls for Pumpkin. Timed server polls with private ballots, results and one vote per player.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::kit::plain_input;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    max_seconds: u64,
    max_ballots: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            max_seconds: 86400,
            max_ballots: 2000,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug, PartialEq)]
struct Poll {
    question: String,
    choices: Vec<String>,
    ends: u64,
    votes: BTreeMap<String, usize>,
    announced: bool,
}
impl Poll {
    fn new(text: &str, ends: u64) -> Option<Self> {
        let mut parts = text.split('|').map(str::trim);
        let question = parts.next()?.to_owned();
        let mut choices: Vec<String> = Vec::new();
        for part in parts {
            if !plain_input(part, 50) || choices.iter().any(|v| v.to_lowercase() == part.to_lowercase()) {
                return None;
            }
            choices.push(part.into())
        }
        if !plain_input(&question, 100) || !(2..=6).contains(&choices.len()) {
            return None;
        }
        Some(Self {
            question,
            choices,
            ends,
            votes: BTreeMap::new(),
            announced: false,
        })
    }
    fn validate(&self) -> bool {
        Self::new(&format!("{}|{}", self.question, self.choices.join("|")), self.ends)
            .is_some_and(|p| p.question == self.question && p.choices == self.choices)
            && self.votes.values().all(|n| *n < self.choices.len())
    }
    fn open(&self, now: u64) -> bool {
        !self.announced && now < self.ends
    }
    fn cast(&mut self, key: String, choice: usize, now: u64, limit: usize) -> bool {
        if !self.open(now)
            || !(1..=self.choices.len()).contains(&choice)
            || self.votes.len() >= limit
            || self.votes.contains_key(&key)
        {
            return false;
        }
        self.votes.insert(key, choice - 1);
        true
    }
    fn display(&self, now: u64, th: bool) -> String {
        let mut totals = vec![0usize; self.choices.len()];
        for value in self.votes.values() {
            totals[*value] += 1
        }
        let open = self.open(now);
        let line = self
            .choices
            .iter()
            .enumerate()
            .map(|(i, v)| {
                if open {
                    format!("&e{} &f{v}", i + 1)
                } else {
                    format!("{v} &a{}", totals[i])
                }
            })
            .collect::<Vec<_>>()
            .join(" &8| &f");
        let tail = if open {
            format!(
                "/poll vote <{}>  {}s",
                if th { "เลข" } else { "number" },
                self.ends - now
            )
        } else {
            format!("{} {}", self.votes.len(), if th { "เสียง" } else { "votes" })
        };
        format!("&6{} &7• {tail}\n{line}", self.question)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_and_ambiguous_options() {
        for v in ["|a|b", "Q|a", "Q|A|a", "Q|a|", "&cQ|a|b", "Q|a|b|c|d|e|f|g"] {
            assert!(Poll::new(v, 20).is_none(), "{v}")
        }
    }
    #[test]
    fn ballots_are_sealed_unique_and_restart_safe() {
        let mut p = Poll::new("แผนที่ไหน | หิมะ | ทะเล", 10).unwrap();
        assert!(!p.cast("a".into(), 0, 9, 4));
        assert!(p.cast("a".into(), 2, 9, 4));
        let mut p: Poll = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(!p.cast("a".into(), 1, 9, 4));
        assert!(!p.cast("b".into(), 1, 10, 4));
        assert!(!p.cast("b".into(), 1, 9, 1));
        assert!(!p.display(9, true).contains("&a1"));
        assert!(p.display(10, true).contains("ทะเล &a1"));
        p.votes.insert("x".into(), 99);
        assert!(!p.validate());
    }
}
