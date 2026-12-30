//! Portals for Pumpkin. Admin-defined walk-through gates with safe arrivals and loop protection.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::{kit::label, travel::Spot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    cooldown_seconds: u64,
    capacity: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            cooldown_seconds: 5,
            capacity: 100,
        }
    }
}

#[derive(Clone, Serialize, Deserialize, Debug)]
struct Gate {
    a: Spot,
    b: Spot,
    destination: Spot,
    enabled: bool,
}
fn intersects(a: i32, b: i32, x: i32, y: i32) -> bool {
    a.min(b) <= x.max(y) && x.min(y) <= a.max(b)
}
impl Gate {
    fn contains(&self, pos: &Spot) -> bool {
        self.overlaps(pos, pos)
    }
    fn overlaps(&self, a: &Spot, b: &Spot) -> bool {
        self.a.world == a.world
            && intersects(self.a.x, self.b.x, a.x, b.x)
            && intersects(self.a.y, self.b.y, a.y, b.y)
            && intersects(self.a.z, self.b.z, a.z, b.z)
    }
    fn valid(&self) -> bool {
        self.a.world == self.b.world
            && self.a.valid()
            && self.b.valid()
            && self.destination.valid()
            && self.a.x.abs_diff(self.b.x) < 32
            && self.a.y.abs_diff(self.b.y) < 32
            && self.a.z.abs_diff(self.b.z) < 32
            && !self.contains(&self.destination)
    }
}
type Map = BTreeMap<String, Gate>;
fn valid(gates: &Map) -> bool {
    gates.len() <= 500
        && gates
            .iter()
            .all(|(k, g)| label(k) && g.valid() && gates.iter().all(|(name, v)| name == k || !g.overlaps(&v.a, &v.b)))
}
#[derive(Default)]
struct Watch {
    inside: bool,
    until: u64,
}
impl Watch {
    fn entered(&mut self, in_gate: bool, now: u64, blocked: bool) -> bool {
        let was = std::mem::replace(&mut self.inside, in_gate);
        in_gate && !was && !blocked && now >= self.until
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn p(x: i32) -> Spot {
        Spot {
            world: "world".into(),
            x,
            y: 66,
            z: 1,
        }
    }
    #[test]
    fn bounds_include_both_corners_but_not_destination() {
        let mut g = Gate {
            a: p(1),
            b: p(-2),
            destination: p(5),
            enabled: true,
        };
        assert!(g.valid() && g.contains(&p(-2)) && g.contains(&p(1)));
        assert!(g.overlaps(&p(-5), &p(-2)));
        assert!(!g.overlaps(&p(3), &p(2)));
        g.destination = p(-1);
        assert!(!g.valid());
        g.b.world = "other".into();
        assert!(!g.valid());
    }
    #[test]
    fn leaving_and_reentering_is_required_after_arrival() {
        let mut w = Watch::default();
        assert!(w.entered(true, 1, false));
        w.until = 5;
        assert!(!w.entered(true, 9, false));
        assert!(!w.entered(false, 10, false));
        assert!(!w.entered(true, 12, true));
        assert!(!w.entered(true, 14, false));
        assert!(!w.entered(false, 16, false));
        assert!(w.entered(true, 17, false))
    }
}
