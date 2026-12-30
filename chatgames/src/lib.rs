//! ChatGames for Pumpkin. Quick maths and word games with a persistent high score table.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::kit::{msg, plain_input};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    round_seconds: u64,
    interval_seconds: u64,
    minimum_players: usize,
    words: Vec<String>,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            round_seconds: 30,
            interval_seconds: 0,
            minimum_players: 2,
            words: [
                "diamond",
                "pumpkin",
                "village",
                "emerald",
                "copper",
                "enchanted",
                "lantern",
                "creeper",
                "redstone",
                "chest",
                "furnace",
                "beacon",
            ]
            .iter()
            .map(|s| (*s).to_owned())
            .collect(),
        }
    }
}
struct Round {
    question: String,
    answer: String,
    until: u64,
    attempts: BTreeMap<String, u64>,
}
impl Round {
    fn new(cfg: &Config, math: bool, seed: u64, now: u64, th: bool) -> Self {
        let (question, answer) = if math {
            let a = 11 + seed % 39;
            let b = 2 + (seed / 41) % 9;
            let (op, n) = match (seed / 401) % 3 {
                0 => ("+", a + b),
                1 => ("-", a - b),
                _ => ("×", a * b),
            };
            (format!("{a} {op} {b} = ?"), n.to_string())
        } else {
            let word = &cfg.words[seed as usize % cfg.words.len()];
            // A typing race works with combining vowel marks and non-Latin scripts.
            (
                format!("{} &e{word}", msg(th, "พิมพ์คำนี้", "Type this word")),
                word.clone(),
            )
        };
        Self {
            question,
            answer,
            until: now + cfg.round_seconds,
            attempts: BTreeMap::new(),
        }
    }
    fn prompt(&self, th: bool, now: u64) -> String {
        format!(
            "&6{} &7({}s)\n&f/chatgame answer <{}>",
            self.question,
            self.until.saturating_sub(now),
            msg(th, "คำตอบ", "answer")
        )
    }
    fn check(&mut self, key: &str, text: &str, now: u64) -> Option<bool> {
        if self.until <= now || self.attempts.get(key).is_some_and(|t| now <= *t) {
            return None;
        }
        self.attempts.insert(key.into(), now);
        Some(self.answer.eq_ignore_ascii_case(text.trim()))
    }
}
#[derive(Clone, Serialize, Deserialize)]
struct Score {
    name: String,
    wins: u32,
}
type Scores = BTreeMap<String, Score>;
fn top(scores: &Scores) -> String {
    let mut table = scores.values().collect::<Vec<_>>();
    table.sort_by(|a, b| b.wins.cmp(&a.wins).then(a.name.cmp(&b.name)));
    table
        .into_iter()
        .take(10)
        .enumerate()
        .map(|(i, s)| format!("&e#{} &f{} &a{}", i + 1, s.name, s.wins))
        .collect::<Vec<_>>()
        .join("\n")
}
fn good_word(word: &str) -> bool {
    plain_input(word, 32) && !word.chars().any(char::is_whitespace)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn attempts_expire_and_case_does_not_matter() {
        let cfg = Config {
            words: vec!["Banana".into()],
            ..Default::default()
        };
        let mut r = Round::new(&cfg, false, 8, 20, true);
        assert_eq!(r.check("a", "wrong", 23), Some(false));
        assert_eq!(r.check("a", "banana", 23), None);
        assert_eq!(r.check("b", "BANANA", 23), Some(true));
        assert_eq!(r.check("a", "banana", 50), None);
        assert!(good_word("ต้นไม้") && !good_word("two words") && !good_word("&lcolor"));
    }
    #[test]
    fn sums_and_sorting() {
        let cfg = Config::default();
        for seed in 0..5000 {
            let round = Round::new(&cfg, true, seed, 10, false);
            let fields = round.question.split_whitespace().collect::<Vec<_>>();
            let a = fields[0].parse::<u32>().unwrap();
            let b = fields[2].parse::<u32>().unwrap();
            let n = match fields[1] {
                "+" => a + b,
                "-" => a - b,
                "×" => a * b,
                _ => panic!("invalid operator"),
            };
            assert_eq!(round.answer, n.to_string());
            assert!((1..=490).contains(&n));
        }
        let board = Scores::from([
            (
                "x".into(),
                Score {
                    name: "B".into(),
                    wins: 1,
                },
            ),
            (
                "y".into(),
                Score {
                    name: "A".into(),
                    wins: 2,
                },
            ),
        ]);
        assert!(top(&board).starts_with("&e#1 &fA "));
    }
}
