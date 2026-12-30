use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use pumpkin_plugin_api::Server;
const FILE: &str = "points.json";
#[derive(Default)]
struct State {
    book: Book,
    offers: BTreeMap<String, Offer>,
    tracking: BTreeMap<String, String>,
    sent: BTreeMap<String, u64>,
}
impl State {
    fn save(&mut self, cfg: &Config, id: &str, name: &str, spot: Spot, th: bool) -> Reply {
        let mut next = self.book.clone();
        insert(&mut next, id, name, spot.clone(), cfg.limit, th)?;
        kit::commit(&mut self.book, next, FILE, th)?;
        Ok(format!("&a{name} &f{} &7· /wp track {name}", spot.label()))
    }
}
impl Feature for State {
    c::feature!(Config, "Waypoints", "wp", "waypoints");
    const TICKS: u64 = 20;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(1..=200).contains(&cfg.limit)
            || !(10..=600).contains(&cfg.share_seconds)
            || !(1..=20).contains(&cfg.arrival_radius)
        {
            return Err("config.toml (limit / share-seconds / arrival-radius)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        let book: Book = c::load_state(FILE)?;
        if book
            .values()
            .any(|m| m.iter().any(|(name, spot)| !label(name) || !spot.valid()))
        {
            return Err("Invalid points.json".into());
        }
        Ok(Self {
            book,
            ..Default::default()
        })
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let p = call.player()?;
        let id = c::game::key(p);
        let now = c::now_secs();
        let map = self.book.get(&id);
        let get = |name: &str| {
            map.and_then(|m| m.get(name))
                .cloned()
                .ok_or_else(|| msg(th, "ไม่พบจุดที่บันทึก", "Waypoint not found."))
        };
        match args {
            ["set", name] => self.save(cfg, &id, name, Spot::here(p), th),
            ["list"] => {
                let names = map.into_iter().flat_map(|m| m.keys().cloned()).collect::<Vec<_>>();
                if names.is_empty() {
                    return Ok(msg(th, "ยังไม่มีจุด ใช้ /wp set <ชื่อ>", "No points. Use /wp set <name>."));
                }
                Ok(names.chunks(8).map(|chunk| chunk.join(" · ")).collect::<Vec<_>>().join("\n"))
            }
            ["show", name] => Ok(get(name)?.label()),
            ["track", name] => {
                let spot = get(name)?;
                self.tracking.insert(id, (*name).into());
                Ok(format!("&e{name} &f{} &7· /wp stop", spot.label()))
            }
            ["stop"] => {
                self.tracking.remove(&id);
                Ok(msg(th, "หยุดนำทางแล้ว", "Navigation stopped."))
            }
            ["delete", name] => {
                get(name)?;
                let mut next = self.book.clone();
                if let Some(m) = next.get_mut(&id) {
                    m.remove(*name);
                }
                kit::commit(&mut self.book, next, FILE, th)?;
                self.offers.retain(|_, v| v.sender != id || v.name != *name);
                if self.tracking.get(&id).is_some_and(|n| n == name) {
                    self.tracking.remove(&id);
                }
                Ok(msg(th, "ลบจุดแล้ว", "Waypoint removed."))
            }
            ["share", name, target] => {
                let spot = get(name)?;
                let other = call.target(target)?;
                let key = c::game::key(&other);
                if key == id || !other.has_permission("waypoints:use") {
                    return Err(msg(th, "ส่งให้ผู้เล่นนี้ไม่ได้", "Cannot share with this player."));
                }
                if self.sent.get(&id).is_some_and(|t| *t > now) || self.offers.get(&key).is_some_and(|o| o.valid(&self.book, now)) {
                    return Err(msg(th, "รอคำเชิญก่อนหน้าหมดอายุ", "Please wait for the previous invitation."));
                }
                self.sent.insert(id.clone(), now + 10);
                self.offers.insert(
                    key,
                    Offer {
                        sender: id,
                        name: (*name).into(),
                        spot,
                        until: now + cfg.share_seconds,
                    },
                );
                c::tell(
                    &other,
                    &format!("&6[Waypoints] &f{} → {}  &a/wp accept &7· /wp decline  {}s", p.get_name(), name, cfg.share_seconds),
                );
                Ok(msg(th, "ส่งคำเชิญแล้ว", "Invitation sent."))
            }
            ["accept"] | ["accept", _] => {
                let o = self
                    .offers
                    .get(&id)
                    .filter(|o| o.valid(&self.book, now))
                    .ok_or_else(|| msg(th, "ไม่มีคำเชิญ", "No active invitation."))?;
                let name = args.get(1).copied().unwrap_or(&o.name).to_owned();
                let result = self.save(cfg, &id, &name, o.spot.clone(), th)?;
                self.offers.remove(&id);
                Ok(result)
            }
            ["decline"] => {
                self.offers.remove(&id);
                Ok(msg(th, "ปฏิเสธคำเชิญแล้ว", "Invitation declined."))
            }
            _ => Ok("/wp set|show|track|delete <name> · /wp list · /wp stop\n/wp share <name> <player> · /wp accept [name] · /wp decline".into()),
        }
    }
    fn tick(&mut self, cfg: &Config, s: &Server, th: bool) {
        let now = c::now_secs();
        self.sent.retain(|_, t| *t > now);
        self.offers.retain(|_, o| o.valid(&self.book, now));
        self.tracking.retain(|id, name| {
            let Some(spot) = self.book.get(id).and_then(|m| m.get(name)) else {
                return false;
            };
            let Some(p) = c::game::online(s, id).filter(|p| !c::awaiting_login(p) && p.has_permission("waypoints:use"))
            else {
                return false;
            };
            if p.get_world().get_dimension() != spot.world {
                c::action_bar(&p, &format!("&e{name} &7→ {}", spot.world));
                return true;
            }
            let (x, y, z) = p.get_position();
            let dest = spot.center();
            let distance = c::game::dist2((x, y, z), dest).sqrt();
            if distance <= f64::from(cfg.arrival_radius) {
                c::action_bar(&p, &format!("&a{} {name}", msg(th, "ถึงแล้ว", "Arrived at")));
                return false;
            }
            let arrow = direction(dest.0 - x, dest.2 - z, p.get_yaw());
            c::action_bar(
                &p,
                &format!("&e{arrow} {name} &f{distance:.0} m &7Y {:+.0}", dest.1 - y),
            );
            true
        });
    }
}

register_plugin!(kit::App<State>);
