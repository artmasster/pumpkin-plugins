use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use c::travel;
use pumpkin_plugin_api::{Context, Server};
use std::time::{Duration, Instant};
const FILE: &str = "warps.json";
struct Pending {
    at: Spot,
    name: String,
    warp: Warp,
    due: Instant,
}
#[derive(Default)]
struct State {
    directory: Directory,
    pending: BTreeMap<String, Pending>,
    cooldown: BTreeMap<String, u64>,
}
impl State {
    fn remove(&mut self, name: &str, id: Option<&str>, th: bool) -> Reply {
        let mut next = self.directory.clone();
        if !next.remove(name, id) {
            return Err(msg(th, "ไม่พบวาร์ปของคุณ", "No matching warp you own."));
        }
        kit::commit(&mut self.directory, next, FILE, th)?;
        self.pending.retain(|_, v| v.name != name);
        Ok(msg(th, "ลบวาร์ปแล้ว", "Warp deleted."))
    }
}
impl Feature for State {
    c::feature!(Config, "PlayerWarps", "pwarp", "pw", "playerwarps");
    const TICKS: u64 = 5;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(1..=50).contains(&cfg.limit)
            || !(1..=5000).contains(&cfg.capacity)
            || cfg.warmup_seconds > 60
            || cfg.cooldown_seconds > 3600
        {
            return Err("config.toml (limit / capacity / warmup-seconds / cooldown-seconds)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        let directory: Directory = c::load_state(FILE)?;
        if directory
            .places
            .iter()
            .any(|(name, w)| !label(name) || !w.spot.valid() || w.owner.is_empty())
        {
            return Err("Invalid warps.json".into());
        }
        Ok(Self {
            directory,
            ..Default::default()
        })
    }
    fn setup(ctx: &Context, _: kit::Shared<Self>) -> Result<(), String> {
        travel::guard(ctx)
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let now = c::now_secs();
        let missing = || msg(th, "ไม่พบจุดวาร์ป", "Warp not found.");
        let normalize = |name: &str| name.to_ascii_lowercase();
        match args {
            ["list" | "favorites" | "mine"] | ["list" | "favorites" | "mine", _] => {
                let page = args.get(1).map_or(1, |s| s.parse::<usize>().unwrap_or(0));
                if !(1..=1000).contains(&page) {
                    return Err(call.usage("/pw list [page]"));
                }
                let id = if args[0] == "list" {
                    String::new()
                } else {
                    c::game::key(call.player()?)
                };
                let fav = self.directory.favorites.get(&id);
                let lines = self
                    .directory
                    .places
                    .iter()
                    .filter(|(name, w)| match args[0] {
                        "favorites" => fav.is_some_and(|set| set.contains(*name)),
                        "mine" => w.owner == id,
                        _ => true,
                    })
                    .skip((page - 1) * 7)
                    .take(7)
                    .map(|(name, w)| format!("&e{name} &7· {}", w.name))
                    .collect::<Vec<_>>();
                if lines.is_empty() {
                    return Ok(missing());
                }
                Ok(format!("/pw visit <name> &7· {page}\n{}", lines.join("\n")))
            }
            ["remove", name] => {
                call.require_admin()?;
                self.remove(&normalize(name), None, th)
            }
            ["delete", name] => self.remove(&normalize(name), Some(&c::game::key(call.player()?)), th),
            ["set", name] => {
                let p = call.player()?;
                let spot = Spot::here(p);
                if !travel::can_move(p) || !c::game::Build::new(p).allowed((spot.x, spot.y, spot.z)) {
                    return Err(msg(th, "ไม่มีสิทธิ์สร้างวาร์ปที่นี่", "You cannot create a warp here."));
                }
                spot.landing(call.server, th)?;
                let name = normalize(name);
                let mut next = self.directory.clone();
                next.create(
                    &name,
                    Warp {
                        owner: c::game::key(p),
                        name: p.get_name(),
                        spot,
                    },
                    cfg,
                    th,
                )?;
                kit::commit(&mut self.directory, next, FILE, th)?;
                Ok(format!(
                    "{} /pw visit {name}",
                    msg(th, "สร้างวาร์ปสาธารณะแล้ว", "Public warp created.")
                ))
            }
            ["favorite" | "fav", name] => {
                let name = normalize(name);
                if !self.directory.places.contains_key(&name) {
                    return Err(missing());
                }
                let mut next = self.directory.clone();
                let added = next
                    .favorite(c::game::key(call.player()?), &name)
                    .ok_or_else(|| msg(th, "บันทึกได้ 50 จุด", "Up to 50 favorites."))?;
                kit::commit(&mut self.directory, next, FILE, th)?;
                Ok(if added {
                    msg(th, "เพิ่มในรายการโปรดแล้ว", "Added to favorites.")
                } else {
                    msg(th, "เอาออกจากรายการโปรดแล้ว", "Removed from favorites.")
                })
            }
            ["cancel"] => {
                self.pending.remove(&c::game::key(call.player()?));
                Ok(msg(th, "ยกเลิกแล้ว", "Cancelled."))
            }
            ["visit", name] | ["go", name] | [name] if args.len() > 1 || *name != "help" => {
                let name = normalize(name);
                let warp = self.directory.places.get(&name).ok_or_else(missing)?;
                let p = call.player()?;
                let key = c::game::key(p);
                if let Some(t) = self.cooldown.get(&key).filter(|t| **t > now) {
                    return Err(format!("{} {}s", msg(th, "รอ", "Wait"), t - now));
                }
                if self.pending.contains_key(&key) {
                    return Err("/pw cancel".into());
                }
                if !travel::can_move(p) {
                    return Err(msg(th, "เดินทางไม่ได้ในขณะนี้", "Travel locked."));
                }
                self.pending.insert(
                    key,
                    Pending {
                        at: Spot::here(p),
                        name: name.clone(),
                        warp: warp.clone(),
                        due: Instant::now() + Duration::from_secs(cfg.warmup_seconds),
                    },
                );
                Ok(format!(
                    "{} {}s · {name} &7/pw cancel",
                    msg(th, "อยู่กับที่", "Stand still"),
                    cfg.warmup_seconds
                ))
            }
            _ => Ok(
                "/pw set|visit|delete|favorite <name>\n/pw list · /pw mine · /pw favorites · /pw cancel".to_owned()
                    + if call.admin { " · /pw remove <name>" } else { "" },
            ),
        }
    }
    fn tick(&mut self, cfg: &Config, s: &Server, th: bool) {
        let now = c::now_secs();
        self.cooldown.retain(|_, t| *t > now);
        self.pending.retain(|id, req| {
            let Some(p) =
                c::game::online(s, id).filter(|p| !c::awaiting_login(p) && p.has_permission("playerwarps:use"))
            else {
                return false;
            };
            if req.at != Spot::here(&p) || self.directory.places.get(&req.name) != Some(&req.warp) {
                c::tell(&p, &msg(th, "&cยกเลิกการวาร์ป", "&cWarp cancelled."));
                return false;
            }
            if Instant::now() < req.due {
                return true;
            }
            match req.warp.spot.arrive(s, &p, th) {
                Ok(()) => {
                    self.cooldown.insert(id.clone(), now + cfg.cooldown_seconds);
                    c::tell(&p, &format!("&a[PlayerWarps] {}", req.name))
                }
                Err(e) => c::tell(&p, &format!("&c[PlayerWarps] {e}")),
            }
            false
        });
    }
}

register_plugin!(kit::App<State>);
