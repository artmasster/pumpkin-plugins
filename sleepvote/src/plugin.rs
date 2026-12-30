use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use pumpkin_plugin_api::{Server, common::GameMode, player::Player, wit::pumpkin::plugin::world::World};

#[derive(Default)]
struct State {
    night: Ballot,
    clear: Ballot,
}
fn eligible(p: &Player) -> bool {
    !matches!(p.get_gamemode(), GameMode::Spectator)
        && p.has_permission("sleepvote:use")
        && matches!(
            p.get_world().get_dimension().as_str(),
            "minecraft:overworld" | "overworld"
        )
}
fn weather(w: &World) -> bool {
    w.is_raining() || w.is_thundering()
}
impl State {
    fn update(&mut self, cfg: &Config, s: &Server, now: u64) -> Option<(World, Vec<Player>, BTreeSet<String>)> {
        let world = s
            .get_all_worlds()
            .into_iter()
            .find(|w| matches!(w.get_dimension().as_str(), "minecraft:overworld" | "overworld"))?;
        let players = kit::active(s).filter(eligible).collect::<Vec<_>>();
        let keys = players.iter().map(c::game::key).collect::<BTreeSet<_>>();
        self.night
            .refresh(now, morning(world.get_time_of_day()).is_some(), &keys);
        self.clear.refresh(now, cfg.allow_clear && weather(&world), &keys);
        Some((world, players, keys))
    }
}
impl Feature for State {
    c::feature!(Config, "SleepVote", "sleepvote", "nightskip");
    const TICKS: u64 = 60;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(1..=100).contains(&cfg.percent)
            || !(1..=10000).contains(&cfg.minimum)
            || !(10..=900).contains(&cfg.vote_seconds)
        {
            return Err("config.toml (percent / minimum / vote-seconds)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        Ok(Self::default())
    }
    fn reconfigure(&mut self, _: &Config) -> Result<(), String> {
        *self = Self::default();
        Ok(())
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let now = c::now_secs();
        let (w, players, keys) = self
            .update(cfg, call.server, now)
            .ok_or_else(|| msg(th, "ไม่พบโลกหลัก", "Overworld unavailable."))?;
        let need = cfg.required(keys.len());
        let status = || {
            format!(
                "/sleepvote night {}/{}   {}   /sleepvote cancel",
                self.night.voters.len(),
                need,
                if cfg.allow_clear {
                    format!("/sleepvote clear {}/{}", self.clear.voters.len(), need)
                } else {
                    String::new()
                }
            )
        };
        if matches!(args, [] | ["status"] | ["help"]) {
            return Ok(status());
        }
        let id = c::game::key(call.player()?);
        if !keys.contains(&id) {
            return Err(msg(
                th,
                "โหวตในโลกหลักเมื่อไม่ได้เป็นผู้ชม",
                "Only non-spectators in the overworld can vote.",
            ));
        }
        let (ballot, is_night) = match args {
            ["cancel"] => {
                self.night.voters.remove(&id);
                self.clear.voters.remove(&id);
                return Ok(msg(th, "ถอนคะแนนแล้ว", "Vote withdrawn."));
            }
            ["night"] if morning(w.get_time_of_day()).is_some() => (&mut self.night, true),
            ["night"] => return Err(msg(th, "ตอนนี้ไม่ใช่เวลากลางคืน", "It is not night now.")),
            ["clear"] if cfg.allow_clear && weather(&w) => (&mut self.clear, false),
            ["clear"] if cfg.allow_clear => return Err(msg(th, "ฟ้าเปิดอยู่แล้ว", "Weather is already clear.")),
            _ => return Err(status()),
        };
        let added = ballot.add(id, now, cfg.vote_seconds);
        let passed = ballot.voters.len() >= need;
        let result = if passed {
            ballot.voters.clear();
            if is_night {
                let time = morning(w.get_time_of_day()).ok_or_else(|| msg(th, "หมดเวลากลางคืน", "Night ended."))?;
                w.set_time_of_day(time);
                msg(th, "โหวตผ่าน ข้ามไปเช้าแล้ว", "Vote passed. Good morning!")
            } else {
                w.set_thundering(false);
                w.set_raining(false);
                msg(th, "โหวตผ่าน ฟ้าเปิดแล้ว", "Vote passed. Skies cleared.")
            }
        } else {
            format!(
                "/sleepvote {}  {}/{}  {}s",
                if is_night { "night" } else { "clear" },
                ballot.voters.len(),
                need,
                ballot.expires.saturating_sub(now)
            )
        };
        if passed || (added && ballot.announce_start(now)) {
            for p in players {
                if c::game::key(&p) != c::game::key(call.player()?) {
                    c::tell(&p, &format!("&6[SleepVote] &f{result}"))
                }
            }
        }
        Ok(result)
    }
    fn tick(&mut self, cfg: &Config, s: &Server, _: bool) {
        if !self.night.voters.is_empty() || !self.clear.voters.is_empty() {
            self.update(cfg, s, c::now_secs());
        }
    }
}

register_plugin!(kit::App<State>);
