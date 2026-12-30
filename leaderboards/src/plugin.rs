use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use pumpkin_plugin_api::{
    Context, CustomStatistic as Stat, Server,
    events::{EventHandler, EventPriority, FromIntoEvent, PlayerLeaveEvent},
    player::Player,
};
const FILE: &str = "scores.json";
struct State {
    roster: Roster,
    dirty: bool,
    sampled: u64,
    saved: u64,
}
impl State {
    fn collect(&mut self, cfg: &Config, p: &Player) {
        if c::awaiting_login(p) {
            return;
        }
        let key = c::game::key(p);
        let name = p.get_name();
        if excluded(cfg, &name) {
            self.dirty |= self.roster.remove(&key).is_some();
            return;
        }
        let values = [
            Stat::PlayTime,
            Stat::MobKills,
            Stat::PlayerKills,
            Stat::Deaths,
            Stat::Jump,
            Stat::WalkOneCm,
        ]
        .map(|stat| p.get_custom_statistic(stat).max(0) as u32);
        let row = Entry { name, values };
        if self.roster.get(&key) != Some(&row) {
            self.roster.insert(key, row);
            self.dirty = true
        }
    }
    fn sample(&mut self, cfg: &Config, s: &Server, now: u64) {
        if now != self.sampled {
            for p in s.get_all_players() {
                self.collect(cfg, &p)
            }
            self.sampled = now
        }
    }
    fn flush(&mut self, now: u64) -> Result<(), String> {
        if self.dirty && !c::save_json(FILE, &self.roster) {
            return Err("Cannot save scores.json".into());
        }
        self.dirty = false;
        self.saved = now;
        Ok(())
    }
}
struct Leave(kit::Shared<State>);
type LeaveData = <PlayerLeaveEvent as FromIntoEvent>::Data;
impl EventHandler<PlayerLeaveEvent> for Leave {
    fn handle(&self, _: Server, e: LeaveData) -> LeaveData {
        self.0.with(|live| live.state.collect(&live.cfg, &e.player));
        e
    }
}
impl Feature for State {
    c::feature!(Config, "Leaderboards", "leaderboard", "lb", "leaderboards");
    const TICKS: u64 = 200;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(1..=20).contains(&cfg.rows)
            || index(&cfg.default_board).is_none()
            || cfg.excluded.iter().any(|n| !kit::plain_input(n, 32))
        {
            return Err("config.toml (rows / default-board / excluded)".into());
        }
        Ok(())
    }
    fn open(cfg: &Config) -> Result<Self, String> {
        let mut state = Self {
            roster: c::load_state(FILE)?,
            dirty: false,
            sampled: 0,
            saved: 0,
        };
        state.reconfigure(cfg)?;
        Ok(state)
    }
    fn setup(ctx: &Context, shared: kit::Shared<Self>) -> Result<(), String> {
        ctx.register_event_handler(Leave(shared), EventPriority::Normal, false)?;
        Ok(())
    }
    fn reconfigure(&mut self, cfg: &Config) -> Result<(), String> {
        let len = self.roster.len();
        self.roster.retain(|_, v| !excluded(cfg, &v.name));
        self.dirty |= self.roster.len() != len;
        self.sampled = 0;
        Ok(())
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let none = || msg(th, "ยังไม่มีสถิติ", "No statistics yet.");
        let help = || format!("/lb top <{}> [page]\n/lb me · /lb player <name>", BOARDS.join("|"));
        self.sample(cfg, call.server, c::now_secs());
        let (name, page) = match args {
            [] | ["top"] => (cfg.default_board.as_str(), 1),
            ["top", name] => (*name, 1),
            ["top", name, page] => (*name, page.parse::<usize>().unwrap_or(0)),
            ["me"] | ["player", _] => {
                let row = if let ["player", name] = args {
                    self.roster.values().find(|r| r.name.eq_ignore_ascii_case(name))
                } else {
                    self.roster.get(&c::game::key(call.player()?))
                }
                .ok_or_else(none)?;
                let info = (0..BOARDS.len())
                    .map(|i| format!("{} &a{}", title(i, th), render(i, row.values[i])))
                    .collect::<Vec<_>>()
                    .join(" &7· &f");
                return Ok(format!("&6{}\n&f{info}", row.name));
            }
            _ => return Ok(help()),
        };
        let i = index(name).ok_or_else(help)?;
        let start = page
            .checked_sub(1)
            .and_then(|n| n.checked_mul(cfg.rows))
            .ok_or_else(help)?;
        if start >= self.roster.len() {
            return Ok(none());
        }
        let mut lines = vec![format!(
            "&6{} &7{page}/{}",
            title(i, th),
            self.roster.len().div_ceil(cfg.rows)
        )];
        for (rank, row) in ordered(&self.roster, i)
            .into_iter()
            .enumerate()
            .skip(start)
            .take(cfg.rows)
        {
            lines.push(format!(
                "&e#{} &f{}  &a{}",
                rank + 1,
                row.name,
                render(i, row.values[i])
            ));
        }
        Ok(lines.join("\n"))
    }
    fn tick(&mut self, cfg: &Config, s: &Server, _: bool) {
        let now = c::now_secs();
        self.sample(cfg, s, now);
        if now.saturating_sub(self.saved) >= 60 && self.flush(now).is_err() {
            c::log_info("Cannot save scores.json")
        }
    }
    fn close(&mut self) -> Result<(), String> {
        self.flush(c::now_secs())
    }
    fn ipc(&self, _: &str, data: &[u8]) -> Result<Vec<u8>, String> {
        let m: serde_json::Value = serde_json::from_slice(data).map_err(|_| "invalid")?;
        if m["kind"] != "placeholder" {
            return Err("unsupported".into());
        }
        let key = m["uuid"]
            .as_str()
            .unwrap_or_default()
            .replace('-', "")
            .to_ascii_lowercase();
        let v = value(&self.roster, &key, m["params"].as_str().unwrap_or_default());
        Ok(serde_json::json!({"value":v}).to_string().into_bytes())
    }
}

register_plugin!(kit::App<State>);
