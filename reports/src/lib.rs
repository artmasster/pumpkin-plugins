//! Reports for Pumpkin. Private player reports with a staff queue and resolution history.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::kit::{msg, plain_input};
use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    cooldown_seconds: u64,
    capacity: usize,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            cooldown_seconds: 90,
            capacity: 500,
        }
    }
}

#[derive(Serialize, Deserialize, Clone)]
struct Account {
    id: String,
    name: String,
}
#[derive(Serialize, Deserialize, Clone)]
struct Resolution {
    by: Account,
    at: u64,
    note: String,
}
#[derive(Serialize, Deserialize, Clone)]
struct Report {
    number: u64,
    at: u64,
    from: Account,
    target: Account,
    reason: String,
    assigned: Option<Account>,
    resolution: Option<Resolution>,
}
impl Report {
    fn brief(&self, th: bool) -> String {
        let label = if self.resolution.is_some() {
            msg(th, "&aปิดแล้ว", "&aClosed")
        } else if self.assigned.is_some() {
            msg(th, "&eกำลังตรวจ", "&eIn review")
        } else {
            msg(th, "&6รอตรวจ", "&6Open")
        };
        format!("&f#{} {}  {label}", self.number, self.target.name)
    }
    fn show(&self, th: bool) -> String {
        let mut line = format!(
            "{}  &7{} → {}  ({}s)\n&f{}",
            self.brief(th),
            self.from.name,
            self.target.name,
            mcsv_common::now_secs().saturating_sub(self.at),
            self.reason
        );
        if let Some(agent) = &self.assigned {
            line += &format!("\n&b{} {}", msg(th, "ผู้ดูแล", "Assigned to"), agent.name)
        }
        if let Some(done) = &self.resolution {
            line += &format!("\n&a{} &f{}", done.by.name, done.note)
        }
        line
    }
}
#[derive(Serialize, Deserialize, Default, Clone)]
struct Queue {
    last: u64,
    entries: Vec<Report>,
}
impl Queue {
    fn valid(&self) -> bool {
        self.entries.len() <= 5000
            && self.entries.windows(2).all(|w| w[0].number < w[1].number)
            && self.entries.iter().all(|r| {
                r.number > 0
                    && r.number <= self.last
                    && r.from.id != r.target.id
                    && plain_input(&r.reason, 160)
                    && r.resolution.as_ref().is_none_or(|d| plain_input(&d.note, 160))
            })
    }
    fn file(
        &mut self,
        from: Account,
        target: Account,
        reason: String,
        cfg: &Config,
        now: u64,
        th: bool,
    ) -> Result<u64, String> {
        if from.id == target.id {
            return Err(msg(th, "รายงานตัวเองไม่ได้", "You cannot report yourself."));
        }
        if !plain_input(&reason, 160) {
            return Err(msg(
                th,
                "ระบุเหตุผลเป็นข้อความสั้นไม่เกิน 160 ตัวอักษร",
                "Provide a plain reason up to 160 characters.",
            ));
        }
        for r in self.entries.iter().rev().filter(|r| r.from.id == from.id) {
            if r.target.id == target.id && r.resolution.is_none() {
                return Err(format!("#{} {}", r.number, msg(th, "รอตรวจอยู่", "Still open.")));
            }
            let wait = cfg.cooldown_seconds.saturating_sub(now.saturating_sub(r.at));
            if wait > 0 {
                return Err(format!("{} {wait}s", msg(th, "กรุณารอ", "Please wait")));
            }
        }
        let err = || msg(th, "คิวเต็ม กรุณาติดต่อผู้ดูแล", "Queue full. Please contact staff.");
        let number = self.last.checked_add(1).ok_or_else(err)?;
        if self.entries.len() >= cfg.capacity {
            let i = self
                .entries
                .iter()
                .position(|r| r.resolution.is_some())
                .ok_or_else(err)?;
            self.entries.remove(i);
        }
        self.last = number;
        self.entries.push(Report {
            number,
            at: now,
            from,
            target,
            reason,
            assigned: None,
            resolution: None,
        });
        Ok(number)
    }
    fn change(
        &mut self,
        n: u64,
        agent: Account,
        action: &str,
        note: String,
        now: u64,
        th: bool,
    ) -> Result<&Report, String> {
        let r = self
            .entries
            .iter_mut()
            .find(|r| r.number == n && r.resolution.is_none())
            .ok_or_else(|| msg(th, "ไม่พบเรื่องที่เปิดอยู่", "Open report not found."))?;
        if agent.id == r.target.id {
            return Err(msg(
                th,
                "ให้ผู้ดูแลคนอื่นตรวจเรื่องนี้",
                "Another staff member must handle this report.",
            ));
        }
        match action {
            "take" if r.assigned.as_ref().is_none_or(|a| a.id == agent.id) => r.assigned = Some(agent),
            "take" => return Err(msg(th, "มีผู้รับเรื่องแล้ว", "Already assigned.")),
            "close" if plain_input(&note, 160) => {
                r.resolution = Some(Resolution {
                    by: agent,
                    at: now,
                    note,
                })
            }
            _ => return Err("/report close <id> <note>".into()),
        }
        Ok(r)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn a(n: &str) -> Account {
        Account {
            id: n.into(),
            name: n.into(),
        }
    }
    #[test]
    fn queue_never_discards_open_cases() {
        let mut q = Queue::default();
        let cfg = Config {
            capacity: 2,
            ..Default::default()
        };
        let add = |q: &mut Queue, n: &str| q.file(a(n), a("t"), "spam".into(), &cfg, 100, false);
        assert!(add(&mut q, "t").is_err());
        assert_eq!(add(&mut q, "a"), Ok(1));
        assert!(add(&mut q, "a").is_err());
        assert_eq!(add(&mut q, "b"), Ok(2));
        assert!(add(&mut q, "c").is_err());
        assert!(q.change(2, a("t"), "close", "skip".into(), 101, false).is_err());
        assert!(q.change(2, a("admin"), "close", "done".into(), 101, false).is_ok());
        assert_eq!(add(&mut q, "c"), Ok(3));
        assert_eq!(q.entries[0].number, 1);
        assert!(q.valid())
    }
    #[test]
    fn cooldown_and_assignment_survive_restart() {
        let cfg = Config::default();
        let mut q = Queue::default();
        q.file(a("a"), a("b"), "first".into(), &cfg, 20, false).unwrap();
        q.change(1, a("admin"), "take", String::new(), 21, false).unwrap();
        let mut q: Queue = serde_json::from_str(&serde_json::to_string(&q).unwrap()).unwrap();
        assert!(q.change(1, a("mod"), "take", String::new(), 22, false).is_err());
        assert!(q.file(a("a"), a("d"), "second".into(), &cfg, 30, false).is_err());
        assert!(q.file(a("a"), a("d"), "second".into(), &cfg, 110, false).is_ok());
        assert!(q.file(a("a"), a("b"), "duplicate".into(), &cfg, 210, false).is_err());
    }
}
