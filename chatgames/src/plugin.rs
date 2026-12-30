use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use pumpkin_plugin_api::Server;
const FILE: &str = "wins.json";
struct State {
    scores: Scores,
    current: Option<Round>,
    next: u64,
    seed: u64,
}
fn broadcast(s: &Server, text: &str) {
    for p in kit::active(s).filter(|p| p.has_permission("chatgames:use")) {
        for line in text.lines() {
            c::tell(&p, &format!("&6[ChatGames] &f{line}"))
        }
    }
}
impl State {
    fn start(&mut self, cfg: &Config, s: &Server, math: bool, now: u64, th: bool) -> String {
        self.seed = self.seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let round = Round::new(cfg, math, self.seed >> 16, now, th);
        let prompt = round.prompt(th, now);
        self.current = Some(round);
        broadcast(s, &prompt);
        prompt
    }
    fn expire(&mut self, cfg: &Config, s: &Server, now: u64, th: bool) {
        if let Some(r) = self.current.take_if(|r| now >= r.until) {
            broadcast(
                s,
                &format!("{} &e{}", msg(th, "หมดเวลา คำตอบคือ", "Time up. Answer"), r.answer),
            );
            self.next = now + cfg.interval_seconds;
        }
    }
}
impl Feature for State {
    c::feature!(Config, "ChatGames", "chatgame", "chatgames");
    const TICKS: u64 = 20;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(5..=300).contains(&cfg.round_seconds)
            || !(cfg.interval_seconds == 0 || (30..=86400).contains(&cfg.interval_seconds))
            || !(1..=1000).contains(&cfg.minimum_players)
            || cfg.words.is_empty()
            || cfg.words.len() > 5000
            || !cfg.words.iter().all(|w| good_word(w))
        {
            return Err("config.toml (round-seconds / interval-seconds / minimum-players / words)".into());
        }
        Ok(())
    }
    fn open(cfg: &Config) -> Result<Self, String> {
        let now = c::now_secs();
        Ok(Self {
            scores: c::load_state(FILE)?,
            current: None,
            next: now + cfg.interval_seconds,
            seed: now,
        })
    }
    fn reconfigure(&mut self, cfg: &Config) -> Result<(), String> {
        self.next = c::now_secs() + cfg.interval_seconds;
        Ok(())
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let now = c::now_secs();
        self.expire(cfg, call.server, now, th);
        let none = || msg(th, "ยังไม่เปิดเกม", "No game in progress.");
        let reply = |v: String| Ok(if call.player.is_none() { v } else { String::new() });
        match args {
            ["start", kind @ ("math" | "word")] => {
                call.require_admin()?;
                if self.current.is_some() {
                    return Err(msg(th, "มีเกมเปิดอยู่", "Game in progress."));
                }
                reply(self.start(cfg, call.server, *kind == "math", now, th))
            }
            ["stop"] => {
                call.require_admin()?;
                self.current.take().ok_or_else(none)?;
                self.next = now + cfg.interval_seconds;
                let text = msg(th, "ยกเลิกเกมแล้ว", "Game cancelled.");
                broadcast(call.server, &text);
                reply(text)
            }
            ["answer", text] => {
                let p = call.player()?;
                let key = c::game::key(p);
                let r = self.current.as_mut().ok_or_else(none)?;
                match r.check(&key, text, now) {
                    None => return Err(msg(th, "ตอบได้วินาทีละครั้ง", "One answer per second.")),
                    Some(false) => return Err(msg(th, "ยังไม่ถูก", "Try again.")),
                    Some(true) => (),
                }
                let mut next = self.scores.clone();
                let score = next.entry(key).or_insert_with(|| Score {
                    name: String::new(),
                    wins: 0,
                });
                score.name = p.get_name();
                score.wins = score.wins.saturating_add(1);
                let result = format!(
                    "&a{} {} &f{} &7({})",
                    score.name,
                    msg(th, "ตอบถูก", "got it!"),
                    r.answer,
                    score.wins
                );
                kit::commit(&mut self.scores, next, FILE, th)?;
                self.current = None;
                self.next = now + cfg.interval_seconds;
                broadcast(call.server, &result);
                Ok(String::new())
            }
            ["top"] => Ok(if self.scores.is_empty() {
                msg(th, "ยังไม่มีคะแนน", "No winners yet.")
            } else {
                top(&self.scores)
            }),
            ["status"] => Ok(self.current.as_ref().map(|r| r.prompt(th, now)).unwrap_or_else(none)),
            _ => Ok(
                "/chatgame status · /chatgame answer <answer> · /chatgame top".to_owned()
                    + if call.admin {
                        "\n/chatgame start math|word · /chatgame stop"
                    } else {
                        ""
                    },
            ),
        }
    }
    fn tick(&mut self, cfg: &Config, s: &Server, th: bool) {
        let now = c::now_secs();
        self.expire(cfg, s, now, th);
        if cfg.interval_seconds > 0 && self.current.is_none() && now >= self.next {
            if kit::active(s)
                .filter(|p| p.has_permission("chatgames:use"))
                .take(cfg.minimum_players)
                .count()
                >= cfg.minimum_players
            {
                self.start(cfg, s, self.seed & 1 == 0, now, th);
            } else {
                self.next = now + 10
            }
        }
    }
}

register_plugin!(kit::App<State>);
