use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use c::stack;
use pumpkin_plugin_api::{
    Context, Server,
    events::{EventHandler, EventPriority, FromIntoEvent, PlayerLeaveEvent},
    player::Player,
};
use std::collections::BTreeMap;
#[derive(Default)]
struct State {
    counter: u64,
    open: Vec<Trade>,
    cooldown: BTreeMap<String, u64>,
}

fn check(a: &Player, b: &Player, cfg: &Config, th: bool) -> Result<(), String> {
    if c::game::key(a) == c::game::key(b)
        || ![a, b]
            .into_iter()
            .all(|p| p.has_permission("trade:use") && stack::may_transfer(p))
    {
        return Err(msg(
            th,
            "ทั้งคู่ต้องเล่นโหมดเอาชีวิตรอดหรือผจญภัยและไม่ติดสถานะต่อสู้",
            "Both players must be out of combat in survival or adventure mode.",
        ));
    }
    if a.get_world().get_dimension() != b.get_world().get_dimension()
        || c::game::dist2(a.get_position(), b.get_position()) > f64::from(cfg.distance).powi(2)
    {
        return Err(format!(
            "{} {} m",
            msg(th, "อยู่ห่างกันได้ไม่เกิน", "Move within"),
            cfg.distance
        ));
    }
    Ok(())
}
fn held(p: &Player, th: bool) -> Result<Hand, String> {
    let (slot, stack) = stack::held(p, th)?;
    Ok(Hand { slot, stack })
}
fn send(p: &Player, text: &str) {
    c::tell(p, &format!("&6[Trade] &f{text}"))
}
fn preview(t: &Trade, a: &Player, b: &Player, th: bool) -> String {
    if let Some(want) = &t.want {
        format!(
            "{} &e{} &f↔ {} &e{} &a/trade confirm {} &7· /trade cancel",
            a.get_name(),
            t.give.stack.describe(),
            b.get_name(),
            want.stack.describe(),
            t.number
        )
    } else {
        format!(
            "{} &e{} &f{} &a/trade accept &7· /trade cancel",
            a.get_name(),
            t.give.stack.describe(),
            msg(th, "ถือของที่จะแลกแล้วพิมพ์", "Hold your offer and use")
        )
    }
}
fn replace(p: &Player, slot: u8, before: &Plain, after: &Plain) -> Write {
    let Some(next) = after.build() else {
        return Write::Unchanged;
    };
    if p.get_selected_slot() != slot || stack::read(p, slot).ok().flatten().as_ref() != Some(before) {
        return Write::Unchanged;
    }
    p.set_inventory_item(slot, Some(next));
    match stack::read(p, slot).ok().flatten().as_ref() {
        Some(item) if item == after => Write::Applied,
        Some(item) if item == before => Write::Unchanged,
        _ => Write::Uncertain,
    }
}
struct Leave(kit::Shared<State>);
type Data = <PlayerLeaveEvent as FromIntoEvent>::Data;
impl EventHandler<PlayerLeaveEvent> for Leave {
    fn handle(&self, _: Server, e: Data) -> Data {
        let key = c::game::key(&e.player);
        self.0.with(|live| live.state.open.retain(|t| t.other(&key).is_none()));
        e
    }
}
impl State {
    fn update(&mut self, s: &Server, cfg: &Config, th: bool, now: u64) {
        self.cooldown.retain(|_, until| *until > now);
        self.open.retain(|t| {
            let (Some(a), Some(b)) = (c::game::online(s, &t.from), c::game::online(s, &t.to)) else {
                return false;
            };
            if t.until > now && check(&a, &b, cfg, th).is_ok() {
                return true;
            }
            for p in [a, b] {
                if !c::awaiting_login(&p) {
                    send(
                        &p,
                        &msg(th, "คำขอหมดอายุหรือแลกไม่ได้แล้ว", "Request expired or no longer available."),
                    )
                }
            }
            false
        })
    }
}
impl Feature for State {
    c::feature!(Config, "Trade", "trade");
    const TICKS: u64 = 20;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(1..=20).contains(&cfg.distance)
            || !(10..=300).contains(&cfg.timeout_seconds)
            || !(1..=120).contains(&cfg.request_cooldown_seconds)
        {
            return Err("config.toml (distance / timeout-seconds / request-cooldown-seconds)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        Ok(Self::default())
    }
    fn setup(ctx: &Context, shared: kit::Shared<Self>) -> Result<(), String> {
        ctx.register_event_handler(Leave(shared), EventPriority::Normal, false)?;
        Ok(())
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let s = call.server;
        let now = c::now_secs();
        let help = || {
            msg(
                th,
                "ถือของทั้งกองแล้ว /trade <ผู้เล่น> · /trade accept\n/trade status · /trade confirm <เลข> · /trade cancel",
                "Hold an entire stack and /trade <player> · /trade accept\n/trade status · /trade confirm <id> · /trade cancel",
            )
        };
        if args.is_empty() || args == ["help"] || call.player.is_none() {
            return Ok(help());
        }
        let p = call.player()?;
        let key = c::game::key(p);
        let none = || msg(th, "ไม่มีคำขอแลกของ", "No trade pending.");
        self.update(s, cfg, th, now);
        let existing = self.open.iter().position(|t| t.other(&key).is_some());
        let target = match args {
            ["request", name] => Some(*name),
            [name] if !matches!(*name, "accept" | "status" | "cancel" | "decline" | "confirm") => Some(*name),
            _ => None,
        };
        if let Some(target) = target {
            if let Some(time) = self.cooldown.get(&key) {
                return Err(format!("{} {}s", msg(th, "รอ", "Wait"), time - now));
            }
            let other = call.target(target)?;
            let to = c::game::key(&other);
            if existing.is_some() || self.open.iter().any(|t| t.other(&to).is_some()) {
                return Err(msg(th, "มีคำขอค้างอยู่", "Trade already pending."));
            }
            check(p, &other, cfg, th)?;
            let give = held(p, th)?;
            self.counter = self.counter.wrapping_add(1);
            let t = Trade {
                number: self.counter,
                until: now + cfg.timeout_seconds,
                from: key.clone(),
                to,
                give,
                want: None,
                confirmed: BTreeSet::new(),
            };
            send(&other, &preview(&t, p, &other, th));
            self.open.push(t);
            self.cooldown.insert(key, now + cfg.request_cooldown_seconds);
            return Ok(format!(
                "{} {} · /trade cancel",
                msg(th, "ส่งคำขอให้", "Requested a trade with"),
                other.get_name()
            ));
        }
        let idx = existing.ok_or_else(none)?;
        let t = &mut self.open[idx];
        let a = c::game::online(s, &t.from).ok_or_else(none)?;
        let b = c::game::online(s, &t.to).ok_or_else(none)?;
        let other = if key == t.from { &b } else { &a };
        let cancel = || msg(th, "ยกเลิกการแลกของ", "Trade cancelled.");
        if matches!(args, ["cancel"] | ["decline"]) {
            self.open.swap_remove(idx);
            send(other, &cancel());
            return Ok(cancel());
        }
        if held(&a, th).as_ref() != Ok(&t.give) || t.want.as_ref().is_some_and(|w| held(&b, th).as_ref() != Ok(w)) {
            self.open.swap_remove(idx);
            let line = msg(th, "ของในมือเปลี่ยนไป ยกเลิกการแลก", "Held stack changed. Trade cancelled.");
            send(other, &line);
            return Err(line);
        }
        match args {
            ["status"] => Ok(preview(t, &a, &b, th)),
            ["accept"] => {
                if !t.accept(&key, held(p, th)?) {
                    return Err(msg(
                        th,
                        "ตรวจผู้รับคำขอและของที่ถือ ต้องเสนอของต่างกัน",
                        "Only the recipient can accept once. Offer a different stack.",
                    ));
                }
                let text = preview(t, &a, &b, th);
                send(other, &text);
                Ok(text)
            }
            ["confirm", number] => {
                let number = number.parse::<u64>().map_err(|_| help())?;
                if !t.confirm(&key, number, now).ok_or_else(help)? {
                    return Ok(msg(th, "ยืนยันแล้ว รออีกฝ่าย", "Confirmed. Waiting for your partner."));
                }
                let t = self.open.swap_remove(idx);
                let want = t.want.ok_or_else(none)?;
                check(&a, &b, cfg, th)?;
                let outcome = exchange(|i, forward| {
                    let (target, old, new) = if i == 0 {
                        (&a, &t.give, &want)
                    } else {
                        (&b, &want, &t.give)
                    };
                    if forward {
                        replace(target, old.slot, &old.stack, &new.stack)
                    } else {
                        replace(target, old.slot, &new.stack, &old.stack)
                    }
                });
                let text = match outcome {
                    Ok(()) => msg(th, "&aแลกของเรียบร้อย", "&aTrade completed."),
                    Err(Failure::Cancelled) => cancel(),
                    Err(Failure::Review) => {
                        c::log_info(&format!(
                            "Trade #{} needs inventory review: {} {} / {} {}",
                            t.number,
                            t.from,
                            t.give.stack.describe(),
                            t.to,
                            want.stack.describe()
                        ));
                        msg(
                            th,
                            "&cหยุดการแลก โปรดติดต่อผู้ดูแลตรวจของ",
                            "&cTransfer interrupted. Ask staff to check both inventories.",
                        )
                    }
                };
                send(other, &text);
                if outcome.is_ok() { Ok(text) } else { Err(text) }
            }
            _ => Ok(help()),
        }
    }
    fn tick(&mut self, cfg: &Config, s: &Server, th: bool) {
        self.update(s, cfg, th, c::now_secs())
    }
}

register_plugin!(kit::App<State>);
