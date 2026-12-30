use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use c::payouts;
use protocol::Receiver;
use pumpkin_plugin_api::{Server, permissions::NETWORK_TCP_BIND};
const FILE: &str = "votes.json";
struct State {
    book: Book,
    receiver: Option<Receiver>,
}
fn record(book: &mut Book, cfg: &Config, vote: Credit, now: u64, th: bool) -> Reply {
    let s = cfg
        .by_id(&vote.site)
        .ok_or_else(|| msg(th, "ไม่พบเว็บโหวต", "Site not configured."))?;
    let mut next = book.clone();
    next.credit(s, &vote, now).map_err(|why| match why {
        Refused::Duplicate => msg(th, "ได้รับรายการนี้แล้ว", "Vote already recorded."),
        Refused::Cooldown => msg(th, "ยังไม่ถึงเวลาโหวตรอบถัดไป", "Vote cooldown active."),
        Refused::Limit => msg(
            th,
            "ตรวจสอบขนาดหรือยอดค้างใน votes.json",
            "Check event capacity and pending rewards.",
        ),
    })?;
    kit::commit(book, next, FILE, th)?;
    Ok(format!("&a{} · {} {}", s.service, vote.name, book.votes(&vote.name)))
}
impl State {
    fn pay(&mut self, id: &str, name: &str) -> bool {
        payouts::pay(&mut self.book, |b| &mut b.payouts, FILE, id, name)
    }
}
impl Feature for State {
    c::feature!(Config, "Voting", "vote", "voting");
    const EXTRA_PERMISSIONS: &'static [&'static str] = &[NETWORK_TCP_BIND];
    const TICKS: u64 = 2;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !cfg.valid() {
            return Err("config.toml (port / sites / token)".into());
        }
        Ok(())
    }
    fn open(cfg: &Config) -> Result<Self, String> {
        let book: Book = c::load_state(FILE)?;
        if !book.valid() {
            return Err("Invalid votes.json".into());
        }
        Ok(Self {
            book,
            receiver: Receiver::open(cfg.port)?,
        })
    }
    fn reconfigure(&mut self, cfg: &Config) -> Result<(), String> {
        if let Some(receiver) = self.receiver.as_mut().filter(|r| r.port == cfg.port) {
            receiver.clear();
        } else {
            self.receiver = Receiver::open(cfg.port)?;
        }
        Ok(())
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let now = c::now_secs();
        match args {
            [] | ["list"] => {
                let mut links = Vec::new();
                for s in cfg.sites.iter().filter(|s| s.enabled) {
                    if let Some(p) = &call.player {
                        let text = c::color(&format!(
                            "&6[Vote] &b&n{} &7· {} {}",
                            s.service,
                            s.coins,
                            msg(th, "เหรียญ", "coins")
                        ));
                        p.send_system_message(text.click_open_url(&s.url), false);
                    } else {
                        links.push(format!("{} {} {}", s.id, s.service, s.url))
                    }
                }
                if !cfg.sites.iter().any(|v| v.enabled) {
                    return Ok(msg(th, "ยังไม่ได้ตั้งค่าเว็บโหวต", "No voting sites enabled."));
                }
                links.push("/vote top · /vote status · /vote claim".into());
                Ok(links.join("\n"))
            }
            ["top"] => {
                let mut ranks = self.book.tally.values().collect::<Vec<_>>();
                if ranks.is_empty() {
                    return Ok(msg(th, "ยังไม่มีคะแนนโหวต", "No votes yet."));
                }
                ranks.sort_by(|a, b| b.total.cmp(&a.total).then(a.name.cmp(&b.name)));
                Ok(ranks
                    .iter()
                    .take(10)
                    .enumerate()
                    .map(|(i, t)| format!("&e#{} &f{} &a{}", i + 1, t.name, t.total))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            ["status"] if call.console => {
                let mode = self.receiver.as_ref().map_or("off".into(), |r| r.port.to_string());
                Ok(format!(
                    "NuVotifier v2 {mode} · {} sites · {} players",
                    cfg.sites.iter().filter(|s| s.enabled).count(),
                    self.book.tally.len()
                ))
            }
            ["status"] | ["claim"] => {
                let p = call.player()?;
                let name = p.get_name();
                let id = c::game::key(p);
                let queued = || {
                    msg(
                        th,
                        "รอจ่ายเงินผ่าน Basics 0.12 ขึ้นไป ลอง /vote claim อีกครั้ง",
                        "Waiting for Basics 0.12 or newer. Retry /vote claim.",
                    )
                };
                let pending = self.book.payouts.due(&id);
                let due = self
                    .book
                    .coins
                    .get(&id)
                    .copied()
                    .unwrap_or(0)
                    .saturating_add(self.book.coins.get(&name_account(&name)).copied().unwrap_or(0));
                if args == ["status"] || pending == 0 && due == 0 {
                    return Ok(format!(
                        "{} {} · {} {}  &7/vote claim",
                        msg(th, "โหวต", "Votes"),
                        self.book.votes(&name),
                        msg(th, "รอรับ", "Pending coins"),
                        u64::from(due) + u64::from(pending)
                    ));
                }
                if !self.pay(&id, &name) {
                    return Err(queued());
                }
                if due > 0 {
                    let mut next = self.book.clone();
                    next.reserve(&id, &name, now).ok_or_else(queued)?;
                    kit::commit(&mut self.book, next, FILE, th)?;
                    if !self.pay(&id, &name) {
                        return Ok(queued());
                    }
                }
                Ok(format!(
                    "&a+{} {}",
                    u64::from(pending) + u64::from(due),
                    msg(th, "เหรียญ", "coins")
                ))
            }
            ["credit", name, site, event] => {
                if !call.console {
                    return Err(kit::forbidden(th));
                }
                if !username(name) || !reference(event) {
                    return Err(call.usage("/vote credit <player> <site> <event-id>"));
                }
                let vote = Credit {
                    site: (*site).into(),
                    name: (*name).into(),
                    uuid: None,
                    event: format!("console/{event}"),
                };
                record(&mut self.book, cfg, vote, now, th)
            }
            _ => Ok("/vote list · /vote top · /vote status · /vote claim".to_owned()
                + if call.console {
                    "\n/vote credit <player> <site> <event-id>"
                } else {
                    ""
                }),
        }
    }
    fn tick(&mut self, cfg: &Config, _: &Server, th: bool) {
        if let Some(receiver) = &mut self.receiver {
            let now = c::now_secs();
            receiver.poll(now, cfg, |vote| record(&mut self.book, cfg, vote, now, th).is_ok())
        }
    }
    fn ipc(&self, _: &str, data: &[u8]) -> Result<Vec<u8>, String> {
        let v: serde_json::Value = serde_json::from_slice(data).map_err(|_| "invalid")?;
        if v["kind"] != "placeholder" || v["params"] != "votes" {
            return Err("unsupported".into());
        }
        let n = self.book.votes(v["player"].as_str().ok_or("player")?);
        Ok(serde_json::json!({"value":n}).to_string().into_bytes())
    }
}

register_plugin!(kit::App<State>);
