use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use c::payouts;
const FILE: &str = "redemptions.json";
struct State {
    book: Book,
    attempts: BTreeMap<String, u64>,
}
impl State {
    fn pay(&mut self, id: &str, name: &str) -> bool {
        payouts::pay(&mut self.book, |b| &mut b.payouts, FILE, id, name)
    }
}
impl Feature for State {
    c::feature!(Config, "Redeem", "redeem");
    fn validate(cfg: &Config) -> Result<(), String> {
        if !cfg.valid() {
            return Err("config.toml (campaigns / limits / code)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        let book: Book = c::load_state(FILE)?;
        if !book.payouts.valid()
            || book
                .uses
                .iter()
                .any(|(id, rows)| !label(id) || rows.len() > 100000 || rows.values().any(|n| *n == 0))
        {
            return Err("Invalid redemptions.json".into());
        }
        Ok(Self {
            book,
            attempts: BTreeMap::new(),
        })
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let now = c::now_secs();
        let th = call.th;
        let wait = || {
            msg(
                th,
                "รอจ่ายเงินผ่าน Basics ใช้ /redeem claim เพื่อลองอีกครั้ง",
                "Payment queued for Basics. Retry with /redeem claim.",
            )
        };
        let help = || "/redeem <code> · /redeem status · /redeem claim".to_owned();
        if args.is_empty() || args == ["help"] {
            return Ok(help());
        }
        if args == ["status"] && call.admin {
            let lines = cfg
                .campaigns
                .iter()
                .filter(|c| c.enabled)
                .map(|c| format!("{} {}/{}", c.id, self.book.used(&c.id), c.limit))
                .collect::<Vec<_>>();
            let mut status = if lines.is_empty() {
                msg(
                    th,
                    "ยังไม่เปิดโค้ด ตั้งค่า campaigns ใน config.toml",
                    "No active codes. Set campaigns in config.toml.",
                )
            } else {
                lines.join("\n")
            };
            if let Some(p) = &call.player {
                status += &format!(
                    "\n{} {}",
                    msg(th, "แต้ม", "Points"),
                    self.book.points.get(&c::game::key(p)).unwrap_or(&0)
                )
            }
            return Ok(status);
        }
        let p = call.player()?;
        let id = c::game::key(p);
        let name = p.get_name();
        if args == ["claim"] || args == ["status"] {
            if args == ["claim"] && !self.pay(&id, &name) {
                return Err(wait());
            }
            return Ok(format!(
                "{} {}  &7· {} {}",
                msg(th, "แต้ม", "Points"),
                self.book.points.get(&id).unwrap_or(&0),
                msg(th, "รอจ่าย", "Pending coins"),
                self.book.payouts.due(&id)
            ));
        }
        let [code] = args else { return Err(help()) };
        self.attempts.retain(|_, t| *t > now);
        if let Some(t) = self.attempts.get(&id) {
            return Err(format!("{} {}s", msg(th, "กรุณารอ", "Please wait"), t - now));
        }
        self.attempts.insert(id.clone(), now + cfg.cooldown_seconds);
        let invalid = || msg(th, "โค้ดไม่ถูกต้องหรือหมดอายุ", "Invalid or expired code.");
        let campaign = cfg
            .campaigns
            .iter()
            .find(|c| c.enabled && c.code.eq_ignore_ascii_case(code))
            .ok_or_else(invalid)?;
        if campaign.coins > 0 && !payouts::supported(&id) {
            return Err(msg(
                th,
                "ต้องใช้ Basics 0.12 ขึ้นไป ยังไม่หักสิทธิ์",
                "Requires Basics 0.12 or newer. Code not used.",
            ));
        }
        if !self.pay(&id, &name) {
            return Err(wait());
        }
        let mut next = self.book.clone();
        next.apply(campaign, &id, now).map_err(|why| match why {
            Denied::Expired => invalid(),
            Denied::Exhausted => msg(th, "โค้ดครบจำนวนแล้ว", "Code limit reached."),
            Denied::Already => msg(th, "ใช้สิทธิ์ครบแล้ว", "Already redeemed."),
            Denied::Pending => wait(),
            Denied::Overflow => c::save_error(th),
        })?;
        kit::commit(&mut self.book, next, FILE, th)?;
        if !self.pay(&id, &name) {
            return Ok(wait());
        }
        Ok(format!(
            "&a{}  +{} {} · +{} {}",
            msg(th, "รับรางวัลแล้ว", "Redeemed"),
            campaign.points,
            msg(th, "แต้ม", "points"),
            campaign.coins,
            msg(th, "เหรียญ", "coins")
        ))
    }
    fn ipc(&self, _: &str, data: &[u8]) -> Result<Vec<u8>, String> {
        let v: serde_json::Value = serde_json::from_slice(data).map_err(|_| "invalid")?;
        if v["kind"] != "placeholder" || v["params"] != "points" {
            return Err("unsupported".into());
        }
        let key = v["uuid"]
            .as_str()
            .ok_or("player")?
            .replace('-', "")
            .to_ascii_lowercase();
        Ok(
            serde_json::json!({"value":self.book.points.get(&key).copied().unwrap_or(0)})
                .to_string()
                .into_bytes(),
        )
    }
}

register_plugin!(kit::App<State>);
