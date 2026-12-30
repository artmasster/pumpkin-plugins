//! Leaderboards for Pumpkin. Server-wide rankings and player stats from game statistics.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::kit::msg;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

const BOARDS: [&str; 6] = ["time", "mobs", "kills", "deaths", "jumps", "walk"];
fn index(name: &str) -> Option<usize> {
    BOARDS.iter().position(|v| v.eq_ignore_ascii_case(name))
}
fn title(i: usize, th: bool) -> String {
    msg(
        th,
        ["เวลาเล่น", "มอนสเตอร์ที่กำจัด", "ผู้เล่นที่กำจัด", "เสียชีวิต", "กระโดด", "เดิน"][i],
        BOARDS[i],
    )
}
fn render(stat: usize, n: u32) -> String {
    match stat {
        0 => mcsv_common::hms(u64::from(n) / 20),
        5 => format!("{} m", n / 100),
        _ => n.to_string(),
    }
}
#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    rows: usize,
    excluded: Vec<String>,
    default_board: String,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            rows: 8,
            excluded: vec![],
            default_board: "time".into(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, PartialEq, Debug)]
struct Entry {
    name: String,
    values: [u32; 6],
}
type Roster = BTreeMap<String, Entry>;
fn excluded(cfg: &Config, name: &str) -> bool {
    cfg.excluded.iter().any(|n| n.eq_ignore_ascii_case(name))
}
fn ordered(roster: &Roster, stat: usize) -> Vec<&Entry> {
    let mut rows = roster.values().collect::<Vec<_>>();
    rows.sort_unstable_by(|a, b| b.values[stat].cmp(&a.values[stat]).then_with(|| a.name.cmp(&b.name)));
    rows
}
fn value(roster: &Roster, key: &str, param: &str) -> Option<String> {
    let parts = param.split('_').collect::<Vec<_>>();
    match parts.as_slice() {
        [stat] => {
            let i = index(stat)?;
            Some(render(i, roster.get(key)?.values[i]))
        }
        ["top", stat, rank, part] => {
            let i = index(stat)?;
            let pos = rank.parse::<usize>().ok()?.checked_sub(1).filter(|n| *n < 20)?;
            let r = ordered(roster, i).get(pos).copied()?;
            match *part {
                "name" => Some(r.name.clone()),
                "value" => Some(render(i, r.values[i])),
                _ => None,
            }
        }
        _ => None,
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rankings_are_deterministic_and_placeholders_bounded() {
        let mut r = Roster::new();
        for (name, v) in [("B", 3), ("A", 3), ("Z", 4)] {
            r.insert(
                name.into(),
                Entry {
                    name: name.into(),
                    values: [72000, v, 0, 0, 0, 321],
                },
            );
        }
        assert_eq!(value(&r, "B", "time").unwrap(), "1:00:00");
        assert_eq!(value(&r, "B", "walk").unwrap(), "3 m");
        assert_eq!(value(&r, "", "top_mobs_1_value").unwrap(), "4");
        assert_eq!(value(&r, "", "top_mobs_2_name").unwrap(), "A");
        for s in ["top_time_0_name", "top_time_100_name", "top_gold_1_value", "bad"] {
            assert_eq!(value(&r, "B", s), None)
        }
    }
    #[test]
    fn names_checked_case_insensitively() {
        let cfg = Config {
            excluded: vec!["Demo".into()],
            ..Config::default()
        };
        assert!(excluded(&cfg, "DEMO"));
        assert!(!excluded(&cfg, "Demoo"));
    }
}
