//! Block-aligned destinations. Check at use time, even for saved or operator-created locations.
use crate::{game, kit::msg};
use pumpkin_plugin_api::{
    Server, common::GameMode, ipc::send_ipc_message, player::Player, wit::pumpkin::plugin::common::BlockPos,
    world::World,
};
use serde::{Deserialize, Serialize};

use pumpkin_plugin_api::{
    Context,
    events::{EventHandler, EventPriority, FromIntoEvent, PlayerJoinEvent, PlayerTeleportEvent},
};
use std::{
    collections::BTreeMap,
    sync::Mutex,
    time::{Duration, Instant},
};

// Pumpkin disconnects a client that confirms an older teleport after receiving
// a second one. Record external teleports too, even in a re-entrant callback.
static LAST: Mutex<BTreeMap<String, Instant>> = Mutex::new(BTreeMap::new());
const GAP: Duration = Duration::from_millis(1500);
fn remember(p: &Player) {
    let id = game::key(p);
    if let Ok(mut map) = LAST.try_lock() {
        map.retain(|_, t| t.elapsed() < GAP);
        map.insert(id, Instant::now());
    }
}
struct Jump;
struct Join;
type Data<E> = <E as FromIntoEvent>::Data;
impl EventHandler<PlayerTeleportEvent> for Jump {
    fn handle(&self, _: Server, e: Data<PlayerTeleportEvent>) -> Data<PlayerTeleportEvent> {
        if !e.cancelled {
            remember(&e.player)
        }
        e
    }
}
impl EventHandler<PlayerJoinEvent> for Join {
    fn handle(&self, _: Server, e: Data<PlayerJoinEvent>) -> Data<PlayerJoinEvent> {
        remember(&e.player);
        e
    }
}
pub fn guard(ctx: &Context) -> Result<(), String> {
    ctx.register_event_handler(Jump, EventPriority::Lowest, false)?;
    ctx.register_event_handler(Join, EventPriority::Lowest, false)?;
    Ok(())
}
pub fn recent(p: &Player) -> bool {
    let key = game::key(p);
    LAST.try_lock()
        .map_or(true, |m| m.get(&key).is_some_and(|t| t.elapsed() < GAP))
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Spot {
    pub world: String,
    pub x: i32,
    pub y: i32,
    pub z: i32,
}
impl Spot {
    pub fn here(p: &Player) -> Self {
        let (x, y, z) = p.get_position();
        Self {
            world: p.get_world().get_dimension(),
            x: x.floor() as i32,
            y: y.floor() as i32,
            z: z.floor() as i32,
        }
    }
    pub fn center(&self) -> (f64, f64, f64) {
        (f64::from(self.x) + 0.5, f64::from(self.y), f64::from(self.z) + 0.5)
    }
    pub fn label(&self) -> String {
        format!(
            "{} {} {} {}",
            self.world.trim_start_matches("minecraft:"),
            self.x,
            self.y,
            self.z
        )
    }
    pub fn valid(&self) -> bool {
        !self.world.is_empty()
            && self.world.len() <= 128
            && self
                .world
                .bytes()
                .all(|ch| ch.is_ascii_alphanumeric() || b"_./:-".contains(&ch))
            && self.x.unsigned_abs() < 29_999_984
            && self.z.unsigned_abs() < 29_999_984
            && (-2048..=2047).contains(&self.y)
    }
    /// A solid full block below, two blocks of air, inside the border in a loaded chunk.
    pub fn landing(&self, s: &Server, th: bool) -> Result<World, String> {
        let unavailable = || msg(th, "ปลายทางยังไม่โหลด", "Destination is not loaded.");
        let unsafe_spot = || {
            msg(
                th,
                "ต้องมีพื้นเต็มบล็อกและที่ว่างสองบล็อกในเขตโลก",
                "Need safe solid ground and two air blocks inside the border.",
            )
        };
        if !self.valid() {
            return Err(unsafe_spot());
        }
        let w = game::world_named(s, &self.world).ok_or_else(unavailable)?;
        if self.y <= w.get_min_y() || !w.get_border().contains(self.center().0, self.center().2) {
            return Err(unsafe_spot());
        }
        let _loaded = w
            .get_chunk(self.x.div_euclid(16), self.z.div_euclid(16))
            .ok_or_else(unavailable)?;
        let state = |dy| {
            w.get_block_state(BlockPos {
                x: self.x,
                y: self.y + dy,
                z: self.z,
            })
        };
        let base = state(-1);
        if !floor(&base.block_name, base.is_full_cube, base.is_solid, base.is_liquid)
            || !state(0).is_air
            || !state(1).is_air
        {
            return Err(unsafe_spot());
        }
        Ok(w)
    }
    fn entry(&self, p: &Player) -> bool {
        let key = game::key(p);
        let req = serde_json::json!({"kind":"may","player":key,"name":p.get_name(),"world":self.world,"x":self.x,"z":self.z,"need":"access"});
        if !game::protection(send_ipc_message("claims", req.to_string().as_bytes()), false) {
            return false;
        }
        if p.has_permission("regions:bypass") {
            return true;
        }
        let req = serde_json::json!({"kind":"flag","player":key,"world":self.world,"x":self.x,"y":self.y,"z":self.z,"flag":"entry"});
        game::protection(send_ipc_message("regions", req.to_string().as_bytes()), true)
    }
    pub fn arrive(&self, s: &Server, p: &Player, th: bool) -> Result<(), String> {
        if recent(p) {
            return Err(msg(th, "กรุณารอ 2 วินาทีหลังเดินทาง", "Wait two seconds after travelling."));
        }
        if !can_move(p) || !self.entry(p) {
            return Err(msg(
                th,
                "เดินทางไม่ได้ในขณะนี้หรือปลายทางไม่อนุญาต",
                "Travel is locked or entry is restricted.",
            ));
        }
        let w = self.landing(s, th)?;
        remember(p);
        p.teleport(self.center(), None, None, w);
        if Self::here(p) != *self {
            return Err(msg(th, "ยกเลิกการเดินทาง", "Travel cancelled."));
        }
        Ok(())
    }
}
fn floor(name: &str, full: bool, solid: bool, liquid: bool) -> bool {
    full && solid
        && !liquid
        && !matches!(
            name.trim_start_matches("minecraft:"),
            "magma_block"
                | "cactus"
                | "campfire"
                | "soul_campfire"
                | "powder_snow"
                | "pointed_dripstone"
                | "lava"
                | "fire"
                | "sweet_berry_bush"
                | "sculk_shrieker"
        )
}
pub fn can_move(p: &Player) -> bool {
    if crate::awaiting_login(p)
        || p.is_movement_locked()
        || p.get_health() <= 0.0
        || matches!(p.get_gamemode(), GameMode::Spectator)
    {
        return false;
    }
    let req = serde_json::json!({"kind":"travel","uuid":game::key(p)}).to_string();
    ["basics", "pvpcontrol"]
        .iter()
        .all(|id| game::protection(send_ipc_message(id, req.as_bytes()), false))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn checks_coordinates_before_world_access() {
        let mut s = Spot {
            world: "minecraft:overworld".into(),
            x: -2,
            y: -45,
            z: 6,
        };
        assert!(s.valid());
        assert_eq!(s.center(), (-1.5, -45., 6.5));
        s.x = i32::MIN;
        assert!(!s.valid());
        s.x = 0;
        s.y = i32::MAX;
        assert!(!s.valid());
        s.y = 80;
        s.world = "test\n".into();
        assert!(!s.valid());
    }
    #[test]
    fn rejects_danger_and_partial_blocks() {
        assert!(floor("minecraft:stone", true, true, false));
        assert!(!floor("minecraft:magma_block", true, true, false));
        assert!(!floor("minecraft:oak_slab", false, true, false));
        assert!(!floor("water", true, true, true));
    }
}
