//! Waypoints for Pumpkin. Private saved coordinates, sharing by invitation and direction hints in the action bar.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::{
    kit::{label, msg},
    travel::Spot,
};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    limit: usize,
    share_seconds: u64,
    arrival_radius: u32,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            limit: 30,
            share_seconds: 60,
            arrival_radius: 3,
        }
    }
}
type Book = BTreeMap<String, BTreeMap<String, Spot>>;
struct Offer {
    sender: String,
    name: String,
    spot: Spot,
    until: u64,
}
impl Offer {
    fn valid(&self, book: &Book, now: u64) -> bool {
        now < self.until && book.get(&self.sender).and_then(|m| m.get(&self.name)) == Some(&self.spot)
    }
}
fn insert(book: &mut Book, id: &str, name: &str, spot: Spot, max: usize, th: bool) -> Result<(), String> {
    if !label(name) || !spot.valid() {
        return Err(msg(
            th,
            "ชื่อสั้นไม่เกิน 32 ตัว ไม่มีช่องว่าง",
            "Use a single name up to 32 characters.",
        ));
    }
    let map = book.entry(id.into()).or_default();
    if map.contains_key(name) {
        return Err(msg(
            th,
            "ชื่อซ้ำ ลบจุดเดิมหรือเปลี่ยนชื่อ",
            "Name in use. Choose a new name or delete the old point.",
        ));
    }
    if map.len() >= max {
        return Err(msg(th, "บันทึกจุดเต็มแล้ว", "Waypoint limit reached."));
    }
    map.insert(name.into(), spot);
    Ok(())
}
fn direction(dx: f64, dz: f64, yaw: f32) -> &'static str {
    let angle = ((-dx).atan2(dz).to_degrees() - f64::from(yaw) + 22.5).rem_euclid(360.0);
    ["↑", "↗", "→", "↘", "↓", "↙", "←", "↖"][(angle / 45.0) as usize % 8]
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn heading_is_relative_to_look_direction() {
        for (x, z, yaw, arrow) in [
            (0., 1., 0., "↑"),
            (-1., 0., 0., "→"),
            (1., 0., 0., "←"),
            (0., 1., 180., "↓"),
            (1., 0., -90., "↑"),
            (-1., 1., 720., "↗"),
        ] {
            assert_eq!(direction(x, z, yaw), arrow)
        }
    }
    #[test]
    fn share_cannot_overwrite_and_expires_on_deletion_or_timeout() {
        let mut book = Book::new();
        let spot = Spot {
            world: "overworld".into(),
            x: -1,
            y: 80,
            z: 21,
        };
        insert(&mut book, "user", "home", spot.clone(), 1, false).unwrap();
        assert!(insert(&mut book, "user", "home", spot.clone(), 9, false).is_err());
        assert!(insert(&mut book, "user", "shop", spot.clone(), 1, false).is_err());
        let offer = Offer {
            sender: "user".into(),
            name: "home".into(),
            spot,
            until: 200,
        };
        assert!(offer.valid(&book, 199));
        assert!(!offer.valid(&book, 200));
        book.clear();
        assert!(!offer.valid(&book, 150))
    }
}
