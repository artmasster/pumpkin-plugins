use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use c::stack;
use pumpkin_plugin_api::{PersistentDataHolder, player::Player};
const NS: &str = "vaults";
const KEY: &str = "contents_v1";
struct State;
fn locked(th: bool) -> String {
    msg(
        th,
        "คลังถูกระงับเพื่อตรวจสอบข้อมูล กรุณาแจ้งผู้ดูแล",
        "Vault locked. Ask staff to inspect the saved transfer.",
    )
}
// Pumpkin writes player data and inventory to the same player NBT. Keep the
// authoritative contents and the interrupted-transfer record in that snapshot.
fn store(p: &Player, v: &Vault, th: bool) -> Result<(), String> {
    if !v.valid() {
        return Err(locked(th));
    }
    let text = serde_json::to_string(v).map_err(|_| locked(th))?;
    if text.len() > 24_000 {
        return Err(locked(th));
    }
    p.set_string(NS, KEY, &text);
    if p.get_string(NS, KEY) != Some(text) {
        return Err(c::save_error(th));
    }
    Ok(())
}
fn recover(p: &Player, v: &mut Vault, th: bool) -> Result<bool, String> {
    let tx = v.pending.as_ref().ok_or_else(|| locked(th))?;
    let observed = stack::read(p, tx.slot).map_err(|_| locked(th))?;
    let moved = v.resolve(observed.as_ref()).map_err(|_| locked(th))?;
    store(p, v, th)?;
    Ok(moved)
}
fn load(p: &Player, th: bool) -> Result<Vault, String> {
    if !p.has_custom_data(NS, KEY) {
        return Ok(Vault::default());
    }
    let data = p.get_string(NS, KEY).ok_or_else(|| locked(th))?;
    let mut v: Vault = serde_json::from_str(&data).map_err(|_| locked(th))?;
    if !v.valid() {
        return Err(locked(th));
    }
    if v.pending.is_some() {
        recover(p, &mut v, th)?;
    }
    Ok(v)
}
fn transfer(p: &Player, mut v: Vault, tx: Transfer, th: bool) -> Reply {
    let slot = tx.slot;
    let deposit = tx.deposit;
    let description = format!("#{}  {}", tx.cell, tx.stack.describe());
    let item = if deposit {
        None
    } else {
        Some(tx.stack.build().ok_or_else(|| locked(th))?)
    };
    let before = stack::read(p, slot).map_err(|_| stack::ordinary(th))?;
    if before.as_ref() != deposit.then_some(&tx.stack) {
        return Err(msg(th, "ของในช่องเปลี่ยนไป", "Slot changed."));
    }
    v.pending = Some(tx);
    store(p, &v, th)?;
    p.set_inventory_item(slot, item);
    if !recover(p, &mut v, th)? {
        return Err(msg(th, "ย้ายไม่สำเร็จ", "Transfer did not complete."));
    }
    Ok(format!(
        "&a{} &f{description}",
        if deposit {
            msg(th, "ฝากแล้ว", "Deposited")
        } else {
            msg(th, "ถอนแล้ว", "Withdrawn")
        }
    ))
}
impl Feature for State {
    c::feature!(Config, "Vaults", "vault", "pv", "vaults");
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(1..=MAX).contains(&cfg.slots) {
            return Err("config.toml (slots 1..108)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        Ok(Self)
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let help = || {
            msg(
                th,
                "/vault deposit [ช่อง] ฝากทั้งกอง · /vault withdraw <ช่อง> · /vault list [หน้า]",
                "/vault deposit [slot] (entire stack) · /vault withdraw <slot> · /vault list [page]",
            )
        };
        if args == ["help"] || call.player.is_none() {
            return Ok(help());
        }
        let p = call.player()?;
        if !stack::may_transfer(p) {
            return Err(msg(
                th,
                "ใช้คลังได้ในโหมดเอาชีวิตรอดหรือผจญภัย นอกการต่อสู้",
                "Use a vault outside combat in survival or adventure.",
            ));
        }
        let v = load(p, th)?;
        match args {
            [] | ["list"] | ["list", _] => {
                let page = args.get(1).map_or(1, |s| s.parse::<usize>().unwrap_or(0));
                if !(1..=12).contains(&page) {
                    return Err(help());
                }
                let mut lines = vec![format!("&e{}/{}  &7/vault help", v.items.len(), cfg.slots)];
                for (i, s) in v.items.iter().skip((page - 1) * 9).take(9) {
                    lines.push(format!("&e#{i} &f{}", s.describe()))
                }
                Ok(lines.join("\n"))
            }
            ["deposit"] | ["deposit", _] => {
                let cell = match args.get(1) {
                    Some(n) => n
                        .parse::<u8>()
                        .ok()
                        .filter(|i| (1..=cfg.slots).contains(i) && !v.items.contains_key(i)),
                    None => v.free(cfg.slots),
                }
                .ok_or_else(|| msg(th, "คลังเต็มหรือช่องไม่ว่าง", "Vault full or invalid slot."))?;
                let (slot, stack) = stack::held(p, th)?;
                transfer(
                    p,
                    v,
                    Transfer {
                        deposit: true,
                        cell,
                        slot,
                        stack,
                    },
                    th,
                )
            }
            ["withdraw", id] => {
                let cell = id.parse::<u8>().map_err(|_| help())?;
                let stack = v
                    .items
                    .get(&cell)
                    .cloned()
                    .ok_or_else(|| msg(th, "ไม่มีของในช่องนี้", "No item in that slot."))?;
                let slot = (0..36)
                    .find(|i| c::game::is_empty(&p.get_inventory_item(*i)))
                    .ok_or_else(|| msg(th, "ต้องมีช่องว่างในตัวอย่างน้อย 1 ช่อง", "Free one inventory slot first."))?;
                transfer(
                    p,
                    v,
                    Transfer {
                        deposit: false,
                        cell,
                        slot,
                        stack,
                    },
                    th,
                )
            }
            _ => Ok(help()),
        }
    }
}

register_plugin!(kit::App<State>);
