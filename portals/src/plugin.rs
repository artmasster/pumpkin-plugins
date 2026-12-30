use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use c::travel;
use pumpkin_plugin_api::{Context, Server};
use std::collections::BTreeSet;
const FILE: &str = "gates.json";
#[derive(Default)]
struct State {
    gates: Map,
    selections: BTreeMap<String, (Option<Spot>, Option<Spot>)>,
    watch: BTreeMap<String, Watch>,
}
impl Feature for State {
    c::feature!(Config, "Portals", "portal", "portals");
    const TICKS: u64 = 4;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(2..=300).contains(&cfg.cooldown_seconds) || !(1..=500).contains(&cfg.capacity) {
            return Err("config.toml (capacity / cooldown-seconds)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        let gates: Map = c::load_state(FILE)?;
        if !valid(&gates) {
            return Err("Invalid gates.json".into());
        }
        Ok(Self {
            gates,
            ..Default::default()
        })
    }
    fn setup(ctx: &Context, _: kit::Shared<Self>) -> Result<(), String> {
        travel::guard(ctx)
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let missing = || msg(th, "ไม่พบประตู", "No portals found.");
        match args {
            [] | ["list"] => {
                let names = self
                    .gates
                    .iter()
                    .filter(|(_, g)| g.enabled || call.admin)
                    .map(|(name, g)| {
                        if g.enabled {
                            name.clone()
                        } else {
                            format!("&7{name} (off)&f")
                        }
                    })
                    .collect::<Vec<_>>();
                if names.is_empty() {
                    return Ok(missing());
                }
                Ok(names
                    .chunks(8)
                    .map(|line| line.join(" · "))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            ["pos1"] | ["pos2"] => {
                call.require_admin()?;
                let p = call.player()?;
                let here = Spot::here(p);
                let chosen = self.selections.entry(c::game::key(p)).or_default();
                let reply = format!("{} &e{}", args[0], here.label());
                if args[0] == "pos1" {
                    chosen.0 = Some(here)
                } else {
                    chosen.1 = Some(here)
                }
                Ok(reply)
            }
            ["create", name] => {
                call.require_admin()?;
                let p = call.player()?;
                let key = c::game::key(p);
                if !label(name) || self.gates.contains_key(*name) || self.gates.len() >= cfg.capacity {
                    return Err(msg(
                        th,
                        "ตรวจชื่อ จำนวน และชื่อซ้ำ",
                        "Check name, duplicate or portal limit.",
                    ));
                }
                let Some((Some(a), Some(b))) = self.selections.get(&key) else {
                    return Err(call.usage("/portal pos1 · /portal pos2 · /portal create <name>"));
                };
                let gate = Gate {
                    a: a.clone(),
                    b: b.clone(),
                    destination: Spot::here(p),
                    enabled: true,
                };
                if !gate.valid() || self.gates.values().any(|g| g.overlaps(a, b)) {
                    return Err(msg(
                        th,
                        "เลือกมุมในโลกเดียวกันไม่เกิน 32 บล็อกต่อด้าน ไม่ทับประตูหรือทางออก",
                        "Select up to 32 blocks per side in one world. Avoid overlap with gates or own exit.",
                    ));
                }
                gate.destination.landing(call.server, th)?;
                let mut next = self.gates.clone();
                next.insert((*name).into(), gate);
                kit::commit(&mut self.gates, next, FILE, th)?;
                self.selections.remove(&key);
                Ok(format!("{} {name}", msg(th, "สร้างประตูแล้ว", "Portal created.")))
            }
            ["info", name] => {
                call.require_admin()?;
                let g = self.gates.get(*name).ok_or_else(missing)?;
                Ok(format!(
                    "{name} · {} / {} → {}",
                    g.a.label(),
                    g.b.label(),
                    g.destination.label()
                ))
            }
            [op @ ("delete" | "enable" | "disable" | "exit"), name] => {
                call.require_admin()?;
                let mut next = self.gates.clone();
                let gate = next.get_mut(*name).ok_or_else(missing)?;
                match *op {
                    "delete" => {
                        next.remove(*name);
                    }
                    "exit" => {
                        gate.destination = Spot::here(call.player()?);
                        if !gate.valid() {
                            return Err(msg(th, "ทางออกต้องอยู่นอกประตู", "Exit must be outside this portal."));
                        }
                        gate.destination.landing(call.server, th)?;
                    }
                    _ => gate.enabled = *op == "enable",
                }
                kit::commit(&mut self.gates, next, FILE, th)?;
                Ok(format!("&a{name} {op}"))
            }
            _ => Ok(if call.admin {
                msg(
                    th,
                    "/portal pos1 · /portal pos2 แล้วไปยืนทางออก ใช้ /portal create <ชื่อ>",
                    "/portal pos1 · /portal pos2 then stand at the exit and /portal create <name>",
                ) + "\n/portal list · /portal info|exit|enable|disable|delete <name>"
            } else {
                "/portal list".into()
            }),
        }
    }
    fn tick(&mut self, cfg: &Config, s: &Server, th: bool) {
        if self.gates.is_empty() {
            self.watch.clear();
            return;
        }
        let now = c::now_secs();
        let mut seen = BTreeSet::new();
        for p in kit::active(s) {
            let id = c::game::key(&p);
            seen.insert(id.clone());
            let pos = Spot::here(&p);
            let found = self.gates.iter().find(|(_, g)| g.enabled && g.contains(&pos));
            let watch = self.watch.entry(id).or_default();
            if !watch.entered(found.is_some(), now, found.is_some() && travel::recent(&p)) {
                continue;
            }
            let Some((name, g)) = found else { continue };
            if !p.has_permission("portals:use") {
                continue;
            }
            watch.until = now + cfg.cooldown_seconds;
            match g.destination.arrive(s, &p, th) {
                Ok(()) => c::action_bar(&p, &format!("&a→ {name}")),
                Err(e) => c::tell(&p, &format!("&c[Portals] {e}")),
            }
        }
        self.watch.retain(|k, _| seen.contains(k));
    }
}

register_plugin!(kit::App<State>);
