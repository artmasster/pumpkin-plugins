use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use pumpkin_plugin_api::player::Player;
const FILE: &str = "reports.json";
struct State {
    queue: Queue,
}
fn account(p: &Player) -> Account {
    Account {
        id: c::game::key(p),
        name: p.get_name(),
    }
}
impl Feature for State {
    c::feature!(Config, "Reports", "report", "reports");
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(1..=5000).contains(&cfg.capacity) || cfg.cooldown_seconds > 86400 {
            return Err("config.toml (capacity / cooldown-seconds)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        let queue: Queue = c::load_state(FILE)?;
        if !queue.valid() {
            return Err("Invalid reports.json".into());
        }
        Ok(Self { queue })
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let now = c::now_secs();
        let missing = || msg(th, "ไม่พบเรื่อง", "No reports found.");
        match args {
            [kind @ ("mine" | "list" | "history"), rest @ ..] => {
                let own = if *kind == "mine" {
                    Some(c::game::key(call.player()?))
                } else {
                    call.require_admin()?;
                    None
                };
                let page = match rest {
                    [] => 1,
                    [n] => n.parse::<usize>().unwrap_or(0),
                    _ => 0,
                };
                if !(1..=1000).contains(&page) {
                    return Err(call.usage(&format!("/report {kind} [page]")));
                }
                let lines = self
                    .queue
                    .entries
                    .iter()
                    .rev()
                    .filter(|r| match &own {
                        Some(id) => *id == r.from.id,
                        None => r.resolution.is_some() == (*kind == "history"),
                    })
                    .skip((page - 1) * 5)
                    .take(5)
                    .map(|r| r.brief(th))
                    .collect::<Vec<_>>();
                if lines.is_empty() {
                    return Ok(missing());
                }
                Ok(lines.join("\n"))
            }
            ["show", id] => {
                call.require_admin()?;
                self.queue
                    .entries
                    .iter()
                    .find(|r| Some(r.number) == id.parse().ok())
                    .map(|r| r.show(th))
                    .ok_or_else(missing)
            }
            [op @ ("take" | "close"), id, rest @ ..] => {
                call.require_admin()?;
                if *op == "take" && !rest.is_empty() {
                    return Err(call.usage("/report take <id>"));
                }
                let agent = call.player.as_ref().map(account).unwrap_or_else(|| Account {
                    id: "console".into(),
                    name: "Console".into(),
                });
                let mut next = self.queue.clone();
                let r = next.change(id.parse().unwrap_or(0), agent, op, rest.join(" "), now, th)?;
                let source = r.from.id.clone();
                let text = r.brief(th);
                kit::commit(&mut self.queue, next, FILE, th)?;
                if let Some(p) = c::game::online(call.server, &source).filter(|p| !c::awaiting_login(p)) {
                    c::tell(&p, &format!("&6[Reports] {text}"));
                }
                Ok(text)
            }
            ["file", name, rest @ ..] | [name, rest @ ..] if !rest.is_empty() => {
                let from = account(call.player()?);
                let target = account(&call.target(name)?);
                let mut next = self.queue.clone();
                let n = next.file(from, target, rest.join(" "), cfg, now, th)?;
                kit::commit(&mut self.queue, next, FILE, th)?;
                for p in kit::active(call.server).filter(|p| p.has_permission("reports:admin")) {
                    c::tell(&p, &format!("&6[Reports] &f#{}  /report show {}", n, n));
                }
                Ok(format!("{} #{n}", msg(th, "&aส่งเรื่องแล้ว", "&aReport sent.")))
            }
            _ => Ok("/report <player> <reason> · /report mine".to_owned()
                + if call.admin {
                    "\n/report list · show <id> · take <id> · close <id> <note> · history"
                } else {
                    ""
                }),
        }
    }
}

register_plugin!(kit::App<State>);
