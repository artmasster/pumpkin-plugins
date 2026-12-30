use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use pumpkin_plugin_api::{
    Context, Server,
    events::{EntityDamageByEntityEvent, EventHandler, EventPriority, FromIntoEvent},
};
const FILE: &str = "consent.json";
struct State {
    guard: Guard,
    notified: BTreeMap<String, u64>,
}
struct Hit(kit::Shared<State>);
type Damage = <EntityDamageByEntityEvent as FromIntoEvent>::Data;
impl EventHandler<EntityDamageByEntityEvent> for Hit {
    fn handle(&self, s: Server, mut e: Damage) -> Damage {
        if e.cancelled || e.damager_id == e.entity_id || e.damage <= 0.0 {
            return e;
        }
        let players = s.get_all_players();
        let by_id = |id| players.iter().find(|p| p.as_entity().get_id() as i32 == id);
        let (Some(a), Some(b)) = (by_id(e.damager_id), by_id(e.entity_id)) else {
            return e;
        };
        if c::awaiting_login(a)
            || c::awaiting_login(b)
            || !a.has_permission("pvpcontrol:use")
            || !b.has_permission("pvpcontrol:use")
        {
            e.cancelled = true;
            return e;
        }
        let now = c::now_secs();
        let attacker = c::game::key(a);
        let defender = c::game::key(b);
        e.cancelled = !self
            .0
            .with(|live| {
                if live.state.guard.hit(&attacker, &defender, now, &live.cfg) {
                    return true;
                }
                if live.state.notified.get(&attacker).is_none_or(|n| *n <= now) {
                    live.state.notified.insert(attacker, now + 3);
                    c::tell(
                        a,
                        &msg(
                            live.th,
                            "&6[PvP] &fทั้งคู่ต้องเปิด /pvp on ก่อน",
                            "&6[PvP] &fBoth players must use /pvp on first.",
                        ),
                    );
                }
                false
            })
            .unwrap_or(false);
        e
    }
}
impl Feature for State {
    c::feature!(Config, "PvPControl", "pvp", "pvpcontrol");
    const TICKS: u64 = 1200;
    fn validate(cfg: &Config) -> Result<(), String> {
        if cfg.combat_seconds > 600 || cfg.switch_seconds > 600 {
            return Err("config.toml (combat-seconds / switch-seconds)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        Ok(Self {
            guard: Guard {
                players: c::load_state(FILE)?,
                ..Default::default()
            },
            notified: BTreeMap::new(),
        })
    }
    fn setup(ctx: &Context, shared: kit::Shared<Self>) -> Result<(), String> {
        ctx.register_event_handler(Hit(shared), EventPriority::Low, true)?;
        Ok(())
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let now = c::now_secs();
        if let ["status", name] = args {
            let p = call.target(name)?;
            let status = self.guard.status(&c::game::key(&p), cfg, now, th);
            return Ok(format!("{} {status}", p.get_name()));
        }
        let help = "/pvp on|off · /pvp status [player]";
        if !matches!(args, [] | ["status"] | ["on"] | ["off"]) || call.player.is_none() {
            return Ok(help.into());
        }
        let key = c::game::key(call.player()?);
        if let [mode @ ("on" | "off")] = args {
            let enabled = *mode == "on";
            if self.guard.enabled(&key) != enabled {
                let wait = self.guard.wait(&key, cfg, now);
                if wait > 0 {
                    return Err(format!("{} {wait}s", msg(th, "เปลี่ยนได้อีกครั้งใน", "Switch again in")));
                }
                let mut next = self.guard.players.clone();
                next.insert(key.clone(), Consent { enabled, changed: now });
                kit::commit(&mut self.guard.players, next, FILE, th)?;
            }
        }
        Ok(self.guard.status(&key, cfg, now, th))
    }
    fn ipc(&self, _: &str, data: &[u8]) -> Result<Vec<u8>, String> {
        let req: serde_json::Value = serde_json::from_slice(data).map_err(|_| "invalid")?;
        if req["kind"] != "travel" {
            return Err("unsupported".into());
        }
        let key = req["uuid"].as_str().ok_or("missing player")?;
        let ok = self.guard.combat.get(key).is_none_or(|end| *end <= c::now_secs());
        Ok(serde_json::json!({"ok":true,"allowed":ok}).to_string().into_bytes())
    }
    fn tick(&mut self, _: &Config, _: &Server, _: bool) {
        let now = c::now_secs();
        self.notified.retain(|_, n| *n > now);
        self.guard.combat.retain(|_, n| *n > now);
    }
}

register_plugin!(kit::App<State>);
