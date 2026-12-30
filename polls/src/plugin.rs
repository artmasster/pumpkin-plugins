use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use pumpkin_plugin_api::Server;
const FILE: &str = "poll.json";
struct State {
    poll: Option<Poll>,
}
fn announce(s: &Server, text: &str) {
    for p in kit::active(s).filter(|p| p.has_permission("polls:use")) {
        c::tell(&p, &format!("&6[Polls] {text}"));
    }
}
impl State {
    fn finish(&mut self, now: u64, th: bool, s: &Server) -> Result<(), String> {
        if let Some(mut poll) = self.poll.clone().filter(|p| !p.announced && !p.open(now)) {
            poll.announced = true;
            let result = poll.display(now, th);
            kit::commit(&mut self.poll, Some(poll), FILE, th)?;
            announce(s, &result);
        }
        Ok(())
    }
}
impl Feature for State {
    c::feature!(Config, "Polls", "poll", "polls");
    const TICKS: u64 = 40;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(10..=604800).contains(&cfg.max_seconds) || !(1..=20000).contains(&cfg.max_ballots) {
            return Err("config.toml (max-seconds / max-ballots)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        let poll: Option<Poll> = c::load_state(FILE)?;
        if poll.as_ref().is_some_and(|p| !p.validate()) {
            return Err("Invalid poll.json".into());
        }
        Ok(Self { poll })
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let now = c::now_secs();
        self.finish(now, th, call.server)?;
        let none = || msg(th, "ยังไม่มีโพล", "No poll yet.");
        match args {
            ["create", seconds, fields @ ..] => {
                call.require_admin()?;
                if self.poll.as_ref().is_some_and(|p| p.open(now)) {
                    return Err(msg(th, "มีโพลเปิดอยู่แล้ว", "A poll is already open."));
                }
                let time = seconds
                    .parse::<u64>()
                    .ok()
                    .filter(|s| (10..=cfg.max_seconds).contains(s))
                    .ok_or_else(|| format!("10..{}s", cfg.max_seconds))?;
                let poll = Poll::new(&fields.join(" "), now + time)
                    .ok_or_else(|| call.usage("/poll create 90 Question | A | B"))?;
                let question = poll.display(now, th);
                kit::commit(&mut self.poll, Some(poll), FILE, th)?;
                announce(call.server, &question);
                Ok(if call.player.is_none() { question } else { String::new() })
            }
            ["vote", n] => {
                let key = c::game::key(call.player()?);
                let mut p = self.poll.clone().ok_or_else(none)?;
                if !p.open(now) {
                    return Err(msg(th, "ปิดโหวตแล้ว", "Poll closed."));
                }
                if p.votes.contains_key(&key) {
                    return Err(msg(th, "โหวตแล้ว", "Already voted."));
                }
                if p.votes.len() >= cfg.max_ballots {
                    return Err(msg(th, "โพลเต็มแล้ว", "Poll full."));
                }
                if !p.cast(key, n.parse().unwrap_or(0), now, cfg.max_ballots) {
                    return Err(call.usage("/poll vote <number>"));
                }
                kit::commit(&mut self.poll, Some(p), FILE, th)?;
                Ok(msg(th, "&aบันทึกเสียงแล้ว", "&aVote recorded."))
            }
            ["close"] => {
                call.require_admin()?;
                let mut p = self.poll.clone().filter(|p| p.open(now)).ok_or_else(none)?;
                p.ends = now;
                p.announced = true;
                let result = p.display(now, th);
                kit::commit(&mut self.poll, Some(p), FILE, th)?;
                announce(call.server, &result);
                Ok(if call.player.is_none() { result } else { String::new() })
            }
            [] | ["status"] | ["results"] => self.poll.as_ref().map(|p| p.display(now, th)).ok_or_else(none),
            _ => Ok(if call.admin {
                "/poll create 90 Question | A | B · /poll close · /poll reload\n"
            } else {
                ""
            }
            .to_string()
                + "/poll status · /poll vote 1 · /poll results"),
        }
    }
    fn tick(&mut self, _: &Config, s: &Server, th: bool) {
        if self
            .poll
            .as_ref()
            .is_some_and(|p| !p.announced && !p.open(c::now_secs()))
        {
            let _ = self.finish(c::now_secs(), th, s);
        }
    }
}

register_plugin!(kit::App<State>);
