use super::*;
use mcsv_common::{
    self as c,
    kit::{self, Call, Feature, Reply, msg},
};
use pumpkin_plugin_api::register_plugin;

use pumpkin_plugin_api::{
    Context, Server,
    common::GameMode,
    events::{EventHandler, EventPriority, FromIntoEvent, PlayerLeaveEvent, PlayerTeleportEvent},
    player::Player,
};
use std::time::Instant;
const FILE: &str = "courses.json";
struct Run {
    name: String,
    next: usize,
    start: Instant,
    last: (f64, f64, f64),
    checked: Instant,
}
#[derive(Default)]
struct State {
    courses: Courses,
    drafts: BTreeMap<String, (String, Vec<Spot>)>,
    runs: BTreeMap<String, Run>,
}
fn runner(p: &Player) -> bool {
    matches!(p.get_gamemode(), GameMode::Survival | GameMode::Adventure)
        && !p.get_abilities().flying
        && p.get_health() > 0.0
        && !p.is_movement_locked()
        && !p.as_entity().is_fall_flying()
        && p.as_entity().get_vehicle().is_none()
}
fn notify(p: &Player, text: &str) {
    c::tell(p, &format!("&6[Parkour] &f{text}"))
}
struct Teleport(kit::Shared<State>);
struct Leave(kit::Shared<State>);
type Data<E> = <E as FromIntoEvent>::Data;
impl EventHandler<PlayerTeleportEvent> for Teleport {
    fn handle(&self, _: Server, e: Data<PlayerTeleportEvent>) -> Data<PlayerTeleportEvent> {
        if !e.cancelled {
            self.0.with(|live| {
                if live.state.runs.remove(&c::game::key(&e.player)).is_some() {
                    notify(
                        &e.player,
                        &msg(live.th, "ยกเลิกเวลาเมื่อวาร์ป", "Teleport cancelled the run."),
                    )
                }
            });
        }
        e
    }
}
impl EventHandler<PlayerLeaveEvent> for Leave {
    fn handle(&self, _: Server, e: Data<PlayerLeaveEvent>) -> Data<PlayerLeaveEvent> {
        self.0.with(|live| {
            let id = c::game::key(&e.player);
            live.state.runs.remove(&id);
            live.state.drafts.remove(&id);
        });
        e
    }
}
impl Feature for State {
    c::feature!(Config, "Parkour", "parkour");
    const TICKS: u64 = 2;
    fn validate(cfg: &Config) -> Result<(), String> {
        if !(15..=7200).contains(&cfg.timeout_seconds) || !(1..=500).contains(&cfg.capacity) {
            return Err("config.toml (timeout-seconds / capacity)".into());
        }
        Ok(())
    }
    fn open(_: &Config) -> Result<Self, String> {
        let courses: Courses = c::load_state(FILE)?;
        if courses.iter().any(|(k, v)| !label(k) || !v.valid()) {
            return Err("Invalid courses.json".into());
        }
        Ok(Self {
            courses,
            ..Default::default()
        })
    }
    fn setup(ctx: &Context, shared: kit::Shared<Self>) -> Result<(), String> {
        ctx.register_event_handler(Teleport(shared.clone()), EventPriority::Lowest, false)?;
        ctx.register_event_handler(Leave(shared), EventPriority::Normal, false)?;
        Ok(())
    }
    fn command(&mut self, cfg: &Config, call: &Call<'_>, args: &[&str]) -> Reply {
        let th = call.th;
        let missing = || msg(th, "ไม่พบสนาม", "Course not found.");
        let course = |name: &str| self.courses.get(name).ok_or_else(missing);
        match args {
            ["list"] => {
                let rows = self.courses.keys().cloned().collect::<Vec<_>>();
                if rows.is_empty() {
                    return Ok(missing());
                }
                Ok(rows
                    .chunks(8)
                    .map(|line| line.join(" · "))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            ["info", name] => {
                let pads = &course(name)?.pads;
                Ok(pads
                    .iter()
                    .enumerate()
                    .map(|(i, p)| format!("#{i} {}", p.label()))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            ["create", name] => {
                call.require_admin()?;
                let p = call.player()?;
                if !label(name) || self.courses.contains_key(*name) || self.courses.len() >= cfg.capacity {
                    return Err(msg(th, "ตรวจชื่อซ้ำหรือจำนวนสนาม", "Check course name or limit."));
                }
                let spot = Spot::here(p);
                spot.landing(call.server, th)?;
                self.drafts.insert(c::game::key(p), ((*name).into(), vec![spot]));
                Ok(format!("{name} · /parkour checkpoint · /parkour finish"))
            }
            [action @ ("checkpoint" | "finish")] => {
                call.require_admin()?;
                let p = call.player()?;
                let key = c::game::key(p);
                let (name, pads) = self
                    .drafts
                    .get_mut(&key)
                    .ok_or_else(|| call.usage("/parkour create <name>"))?;
                let spot = Spot::here(p);
                if !allowed(pads, &spot) || (*action == "checkpoint" && pads.len() >= 65) {
                    return Err(msg(
                        th,
                        "ใช้จุดไม่ซ้ำในโลกเดียวกัน สูงสุด 64 จุดตรวจ",
                        "Use distinct blocks in one world. Up to 64 checkpoints.",
                    ));
                }
                spot.landing(call.server, th)?;
                if *action == "checkpoint" {
                    pads.push(spot);
                    return Ok(format!("{name} #{}", pads.len() - 1));
                }
                if self.courses.contains_key(name) || self.courses.len() >= cfg.capacity {
                    return Err(msg(th, "ตรวจชื่อซ้ำหรือจำนวนสนาม", "Check course name or limit."));
                }
                let mut next = self.courses.clone();
                let mut final_pads = pads.clone();
                final_pads.push(spot);
                next.insert(
                    name.clone(),
                    Course {
                        pads: final_pads,
                        records: BTreeMap::new(),
                    },
                );
                kit::commit(&mut self.courses, next, FILE, th)?;
                let line = format!("{} /parkour start {name}", msg(th, "สร้างสนามแล้ว", "Course created."));
                self.drafts.remove(&key);
                Ok(line)
            }
            ["delete", name, "confirm"] => {
                call.require_admin()?;
                let mut next = self.courses.clone();
                next.remove(*name).ok_or_else(missing)?;
                kit::commit(&mut self.courses, next, FILE, th)?;
                self.runs.retain(|_, run| run.name != *name);
                Ok(msg(th, "ลบสนามและสถิติแล้ว", "Deleted course and records."))
            }
            ["start", name] => {
                let p = call.player()?;
                let id = c::game::key(p);
                let first = &course(name)?.pads[0];
                if !runner(p) || !c::travel::can_move(p) {
                    return Err(msg(
                        th,
                        "ลงแข่งในโหมดเอาชีวิตรอดหรือผจญภัยโดยไม่บิน",
                        "Run on foot in survival or adventure mode.",
                    ));
                }
                if first != &Spot::here(p) {
                    return Err(format!("{} {}", msg(th, "ยืนที่จุดเริ่ม", "Stand at"), first.label()));
                }
                first.landing(call.server, th)?;
                let start = Instant::now();
                self.runs.insert(
                    id,
                    Run {
                        name: (*name).into(),
                        next: 1,
                        start,
                        last: p.get_position(),
                        checked: start,
                    },
                );
                Ok(format!("&a{name} · {}", msg(th, "เริ่มจับเวลา", "Go!")))
            }
            ["stop"] => {
                let id = c::game::key(call.player()?);
                self.runs.remove(&id);
                Ok(msg(th, "หยุดจับเวลาแล้ว", "Timer stopped."))
            }
            ["top", name] => {
                let mut rows = course(name)?.records.values().collect::<Vec<_>>();
                if rows.is_empty() {
                    return Ok(msg(th, "ยังไม่มีสถิติ", "No records yet."));
                }
                rows.sort_by_key(|row| row.ms);
                Ok(rows
                    .iter()
                    .take(10)
                    .enumerate()
                    .map(|(i, r)| format!("#{} {} &a{}", i + 1, r.name, duration(r.ms)))
                    .collect::<Vec<_>>()
                    .join("\n"))
            }
            _ => Ok(
                "/parkour list · /parkour info|start|top <name> · /parkour stop".to_owned()
                    + if call.admin {
                        "\n/parkour create <name> · /parkour checkpoint · /parkour finish · /parkour delete <name> confirm"
                    } else {
                        ""
                    },
            ),
        }
    }
    fn tick(&mut self, cfg: &Config, s: &Server, th: bool) {
        if self.runs.is_empty() {
            return;
        }
        self.runs.retain(|id, run| {
            let Some(course) = self.courses.get(&run.name) else {
                return false;
            };
            let Some(p) = c::game::online(s, id).filter(|p| !c::awaiting_login(p) && p.has_permission("parkour:use"))
            else {
                return false;
            };
            let pos = p.get_position();
            let here = Spot::here(&p);
            let elapsed = run.start.elapsed();
            let allowance = 2.0 + 12.0 * run.checked.elapsed().as_secs_f64();
            let movement = (run.last.0 - pos.0).hypot(run.last.2 - pos.2);
            if elapsed.as_secs() >= cfg.timeout_seconds
                || here.world != course.pads[0].world
                || !runner(&p)
                || movement > allowance
            {
                notify(&p, &msg(th, "ยกเลิกการจับเวลา", "Run cancelled."));
                return false;
            }
            run.checked = Instant::now();
            run.last = pos;
            let ms = elapsed.as_millis() as u64;
            let total = course.pads.len() - 1;
            if pos.1.fract().abs() < 0.08 {
                match course.progress(run.next, &here) {
                    Step::Moving => (),
                    Step::Next => {
                        notify(&p, &format!("&a#{} · {}", run.next, duration(ms)));
                        run.next += 1;
                    }
                    Step::Skipped => {
                        notify(
                            &p,
                            &msg(th, "ข้ามจุดตรวจ ยกเลิกการจับเวลา", "Checkpoint skipped. Run cancelled."),
                        );
                        return false;
                    }
                    Step::Finish => {
                        let mut next = self.courses.clone();
                        let best = next.get_mut(&run.name).is_some_and(|v| v.finish(id, p.get_name(), ms));
                        if best && kit::commit(&mut self.courses, next, FILE, th).is_err() {
                            notify(&p, &c::save_error(th));
                            return false;
                        }
                        let label = if best {
                            msg(th, "สถิติใหม่", "Personal best")
                        } else {
                            msg(th, "เข้าเส้นชัย", "Finish")
                        };
                        notify(&p, &format!("&a{label} · {} {}", run.name, duration(ms)));
                        return false;
                    }
                }
            }
            if elapsed.as_millis() % 500 < 100 {
                c::action_bar(
                    &p,
                    &format!("&e{}  &f{} · {}/{}", run.name, duration(ms), run.next - 1, total),
                )
            }
            true
        })
    }
}

register_plugin!(kit::App<State>);
