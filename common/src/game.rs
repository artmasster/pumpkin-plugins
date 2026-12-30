//! Helpers many plugins need around players, items, money and the entities they make.
use pumpkin_plugin_api::common::{GameMode, Hand};
use pumpkin_plugin_api::player::Player;
use pumpkin_plugin_api::text::TextComponent;
use pumpkin_plugin_api::uuid::Uuid;
use pumpkin_plugin_api::wit::pumpkin::plugin::common::{NbtTag, NbtTree};
use pumpkin_plugin_api::wit::pumpkin::plugin::world::{Entity, World};
use pumpkin_plugin_api::{ItemStack, Server};

/// A player's UUID as 32 hex digits: the key plugins keep players under.
pub fn key(p: &Player) -> String {
    key_of_uuid(&p.get_id())
}

pub fn key_of_uuid(id: &Uuid) -> String {
    format!("{:016x}{:016x}", id.high, id.low)
}

/// The UUID of a key written by [`key`]; dashes are allowed.
pub fn uuid_of_key(k: &str) -> Option<Uuid> {
    let hex: String = k.chars().filter(|c| *c != '-').collect();
    if hex.len() != 32 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    Some(Uuid { high: u64::from_str_radix(&hex[..16], 16).ok()?, low: u64::from_str_radix(&hex[16..], 16).ok()? })
}

/// The online player with that key.
pub fn online(server: &Server, k: &str) -> Option<Player> {
    uuid_of_key(k).and_then(|u| server.get_player_by_uuid(u))
}

/// The world the server calls `minecraft:overworld` and so on.
pub fn world_named(server: &Server, name: &str) -> Option<World> {
    server.get_all_worlds().into_iter().find(|w| w.get_dimension() == name)
}

/// Squared distance.
pub fn dist2(a: (f64, f64, f64), b: (f64, f64, f64)) -> f64 {
    (a.0 - b.0).powi(2) + (a.1 - b.1).powi(2) + (a.2 - b.2).powi(2)
}

// ---- text for windows -------------------------------------------------------------

/// An item name or lore line with `&` colours, not in italics (the game slants custom names).
pub fn upright(text: &str) -> TextComponent {
    TextComponent::text("").italic(false).add_child(crate::color(text))
}

/// A window button: an item of the game with a name and lore lines.
pub fn button(material: &str, name: &str, lore: &[String]) -> ItemStack {
    let mut stack = ItemStack::new(material, 1);
    if is_empty_stack(&stack) {
        stack = ItemStack::new("minecraft:paper", 1);
    }
    stack.set_custom_name(Some(upright(name)));
    if !lore.is_empty() {
        stack.set_lore(lore.iter().map(|l| upright(l)).collect());
    }
    stack
}

// ---- items --------------------------------------------------------------------------

pub fn is_empty_stack(stack: &ItemStack) -> bool {
    stack.get_count() == 0 || matches!(stack.get_registry_key().as_str(), "" | "air" | "minecraft:air")
}

pub fn is_empty(stack: &Option<ItemStack>) -> bool {
    stack.as_ref().is_none_or(is_empty_stack)
}

/// `minecraft:wheat_seeds` however the server spells an item's kind.
pub fn kind_of(stack: &ItemStack) -> String {
    let key = stack.get_registry_key();
    if key.contains(':') { key } else { format!("minecraft:{key}") }
}

/// Which item of CustomItems a stack is.
pub fn customitem_of(stack: &ItemStack) -> Option<String> {
    let tree = stack.get_custom_data("customitems", "id")?;
    match tree.tags.get(tree.root as usize) {
        Some(NbtTag::StringTag(id)) => Some(id.clone()),
        _ => None,
    }
}

/// A plain item of the game: no name, no enchantments, no other data.
pub fn is_plain(stack: &ItemStack) -> bool {
    stack.get_custom_name().is_none() && stack.get_enchantments().is_empty() && stack.get_components().is_empty()
}

/// Free slots of the 36 in a player's inventory.
pub fn empty_slots(p: &Player) -> usize {
    (0u8..36).filter(|s| is_empty(&p.get_inventory_item(*s))).count()
}

/// Fill stacks of a known item without discarding existing metadata.
pub fn fill_stacks(
    p: &Player,
    count: u32,
    max: u8,
    partial: bool,
    matches: impl Fn(&ItemStack) -> bool,
    create: impl Fn(u8) -> ItemStack,
) -> u32 {
    use crate::inventory::Slot;
    let mut items: Vec<_> = (0..36).map(|i| p.get_inventory_item(i)).collect();
    let slots: Vec<_> = items.iter().map(|slot| match slot {
        Some(stack) if !is_empty_stack(stack) => {
            if matches(stack) { Slot::Matching(stack.get_count()) } else { Slot::Other }
        }
        _ => Slot::Empty,
    }).collect();
    let (changes, left) = crate::inventory::fill(&slots, max, count, partial);
    for (slot, n) in changes {
        let item = if let Some(stack) = items[slot].take().filter(|_| slots[slot] != Slot::Empty) {
            stack.set_count(n);
            stack
        } else {
            create(n)
        };
        p.set_inventory_item(slot as u8, Some(item));
    }
    left
}

/// Give a complete vanilla stack or leave the inventory unchanged.
pub fn give_game(p: &Player, name: &str, count: u32) -> u32 {
    if count == 0 {
        return 0;
    }
    let sample = ItemStack::new(name, 1);
    if is_empty_stack(&sample) {
        return count;
    }
    let kind = kind_of(&sample);
    fill_stacks(p, count, sample.get_max_count().max(1), false, |s| kind_of(s) == kind && is_plain(s), |n| ItemStack::new(&kind, n))
}

/// Put one whole stack (with all its data) into the first empty slot.
pub fn give_stack(p: &Player, stack: ItemStack) -> bool {
    if is_empty_stack(&stack) || stack.get_count() > stack.get_max_count() {
        return false;
    }
    match (0u8..36).find(|s| is_empty(&p.get_inventory_item(*s))) {
        Some(slot) => {
            p.set_inventory_item(slot, Some(stack));
            true
        }
        None => false,
    }
}

/// Ordinary quest materials should never consume named or enchanted equipment.
pub fn matches_material(stack: &ItemStack, item: &str) -> bool {
    if item.starts_with("minecraft:") {
        kind_of(stack) == item && is_plain(stack)
    } else {
        customitem_of(stack).as_deref() == Some(item)
    }
}

fn take(p: &Player, item: &str, mut n: u32) -> u32 {
    for slot in 0u8..36 {
        if n == 0 {
            break;
        }
        let Some(stack) = p.get_inventory_item(slot).filter(|s| matches_material(s, item)) else { continue };
        let have = u32::from(stack.get_count());
        if have <= n {
            p.set_inventory_item(slot, None);
            n -= have;
        } else {
            stack.set_count((have - n) as u8);
            p.set_inventory_item(slot, Some(stack));
            return 0;
        }
    }
    n
}

pub use crate::inventory::DeliveryError;

/// Hand in materials and deliver items and money as one synchronous operation.
/// Reads return independent stacks on Pumpkin. Keep a copy when a later step
/// can fail, including older CustomItems versions that may deliver only part.
pub fn exchange(p: &Player, costs: &[(&str, u32)], grants: &[(&str, u32)], amount: f64) -> Result<(), DeliveryError> {
    let snapshot = !costs.is_empty() || grants.len() > 1 || grants.iter().any(|(item, _)| amount > 0.0 || !item.starts_with("minecraft:"));
    let before = snapshot.then(|| (0u8..36).map(|i| p.get_inventory_item(i)).collect::<Vec<_>>());
    crate::inventory::exchange(costs, grants, amount, |name, n| take(p, name, n), |item, count| {
        if item.starts_with("minecraft:") {
            if is_empty_stack(&ItemStack::new(item, 1)) {
                return Err(DeliveryError::Unavailable(item.to_owned()));
            }
            return if give_game(p, item, count) == 0 { Ok(()) } else { Err(DeliveryError::Full) };
        }
        if count > 64 * 36 {
            return Err(DeliveryError::Full);
        }
        let reply = crate::ipc("customitems", &serde_json::json!({ "kind": "give", "player": key(p), "item": item, "count": count, "exact": true }));
        crate::inventory::confirmed(reply.as_ref(), item)
    }, |value| money::deposit(&p.get_name(), value).is_some(), || {
        if let Some(stacks) = before {
            for (slot, stack) in stacks.into_iter().enumerate() {
                p.set_inventory_item(slot as u8, stack);
            }
        }
    })
}

pub fn give_item(p: &Player, item: &str, count: u32) -> bool {
    exchange(p, &[], &[(item, count)], 0.0).is_ok()
}

/// Take one of what the player holds in their main hand (a creative player keeps it).
pub fn use_one_in_hand(p: &Player) {
    if matches!(p.get_gamemode(), GameMode::Creative) {
        return;
    }
    let inv = p.get_inventory();
    if let Some(stack) = inv.get_item_in_hand(Hand::Right) {
        let n = stack.get_count();
        if n > 1 {
            stack.set_count(n - 1);
            inv.set_item_in_hand(Hand::Right, Some(stack));
        } else {
            inv.set_item_in_hand(Hand::Right, None);
        }
    }
}

/// The item's custom data `namespace:key` when it is a string.
pub fn string_data(stack: &ItemStack, namespace: &str, data_key: &str) -> Option<String> {
    let tree = stack.get_custom_data(namespace, data_key)?;
    match tree.tags.get(tree.root as usize) {
        Some(NbtTag::StringTag(s)) => Some(s.clone()),
        _ => None,
    }
}

pub fn string_tree(text: &str) -> NbtTree {
    NbtTree { root: 0, tags: vec![NbtTag::StringTag(text.to_owned())] }
}

// ---- money (Basics) --------------------------------------------------------------------

/// Money through the Basics plugin, by player name. `None`: Basics is not there or busy.
pub mod money {
    fn ask(kind: &str, player: &str, amount: f64) -> Option<serde_json::Value> {
        crate::ipc("basics", &serde_json::json!({ "kind": kind, "player": player, "amount": amount }))
    }

    pub fn balance(player: &str) -> Option<f64> {
        ask("balance", player, 0.0)?.get("balance")?.as_f64()
    }

    /// The new balance.
    pub fn deposit(player: &str, amount: f64) -> Option<f64> {
        let v = ask("deposit", player, amount)?;
        v.get("ok")?.as_bool()?.then(|| v.get("balance")?.as_f64())?
    }

    /// One pending payout per recipient and plugin. New Basics versions
    /// prefer the UUID, while older hosts still understand the name.
    pub fn settle(player: &str, key: &str, amount: f64, receipt: &str) -> bool {
        crate::ipc("basics", &serde_json::json!({
            "kind": "deposit", "player": player, "uuid": key, "amount": amount, "receipt": receipt,
        })).is_some_and(|v| v.get("ok").and_then(serde_json::Value::as_bool) == Some(true))
    }

    /// `Some(Ok(new balance))`, `Some(Err(balance))` when there is not enough, `None` when
    /// Basics did not answer.
    pub fn withdraw(player: &str, amount: f64) -> Option<Result<f64, f64>> {
        let v = ask("withdraw", player, amount)?;
        let balance = v.get("balance")?.as_f64()?;
        if v.get("ok")?.as_bool()? {
            Some(Ok(balance))
        } else if v.get("error")?.as_str()? == "not enough money" {
            Some(Err(balance))
        } else {
            None
        }
    }
}

// ---- entities a plugin makes ----------------------------------------------------------

static RUN: std::sync::OnceLock<String> = std::sync::OnceLock::new();

/// What this run of the server writes on the entities plugins make: an entity that carries
/// another value is from an earlier run, and nothing owns it any more.
pub fn run_mark() -> &'static str {
    RUN.get_or_init(|| crate::now_secs().to_string())
}

/// Mark an entity as made by this plugin in this run (custom data `<ns>:part`).
pub fn mark(entity: &Entity, ns: &str) {
    entity.set_custom_data(ns, "part", &string_tree(run_mark()));
}

/// Made by this plugin in an earlier run.
pub fn leftover(entity: &Entity, ns: &str) -> bool {
    match entity.get_custom_data(ns, "part") {
        Some(tree) => !matches!(tree.tags.get(tree.root as usize), Some(NbtTag::StringTag(s)) if s == run_mark()),
        None => false,
    }
}

/// Remove what earlier runs left in every world. Returns how many.
pub fn sweep(server: &Server, ns: &str) -> usize {
    let mut removed = 0;
    for world in server.get_all_worlds() {
        for entity in world.get_entities() {
            if leftover(&entity, ns) {
                entity.remove();
                removed += 1;
            }
        }
    }
    removed
}

/// Remove what earlier runs left right around a place (its chunk is loaded now).
pub fn sweep_near(entity: &Entity, ns: &str, reach: f64) {
    for other in entity.get_nearby_entities(reach, reach, reach) {
        if leftover(&other, ns) {
            other.remove();
        }
    }
}

// ---- permissions for changes that do not fire a block event --------------------------

/// The outer IPC error means no instance is installed. A running plugin that cannot
/// answer, including a busy handler, must never be mistaken for an absent one.
pub(crate) fn protection(result: Result<Result<Vec<u8>, String>, ()>, flag: bool) -> bool {
    let Ok(response) = result else { return true };
    let Ok(bytes) = response else { return false };
    let Ok(value) = serde_json::from_slice::<serde_json::Value>(&bytes) else { return false };
    value["ok"] == true && if flag {
        matches!(value["say"].as_str(), Some("allow" | "unset"))
    } else {
        value["allowed"] == true
    }
}

/// Cache only for the duration of one action. Claims covers a column while the
/// Regions decision can change with height, even within a single ore vein.
pub struct Build {
    player: String,
    name: String,
    world: String,
    bypass: bool,
    columns: std::collections::HashMap<(i32, i32), bool>,
}

impl Build {
    pub fn new(p: &Player) -> Self {
        Self {
            player: key(p), name: p.get_name(), world: p.get_world().get_dimension(),
            bypass: p.has_permission("regions:bypass"), columns: Default::default(),
        }
    }

    pub fn allowed(&mut self, (x, y, z): (i32, i32, i32)) -> bool {
        let column = self.columns.entry((x, z)).or_insert_with(|| {
            let request = serde_json::json!({
                "kind": "may", "player": self.player, "name": self.name, "world": self.world,
                "x": x, "z": z, "need": "build"
            });
            protection(pumpkin_plugin_api::ipc::send_ipc_message("claims", request.to_string().as_bytes()), false)
        });
        if !*column || self.bypass { return *column; }
        let request = serde_json::json!({
            "kind": "flag", "flag": "build", "player": self.player,
            "world": self.world, "x": x, "y": y, "z": z
        });
        protection(pumpkin_plugin_api::ipc::send_ipc_message("regions", request.to_string().as_bytes()), true)
    }
}

/// Guard a plant or piece of furniture, including an interaction queued last tick.
pub fn can_build(p: &Player, at: &(String, i32, i32, i32), th: bool) -> bool {
    let mut access = Build::new(p);
    if access.world == at.0 && !matches!(p.get_gamemode(), GameMode::Spectator)
        && access.allowed((at.1, at.2, at.3))
    {
        return true;
    }
    crate::action_bar(p, if th { "&cคุณไม่มีสิทธิ์แก้ไขพื้นที่นี้" } else { "&cYou cannot build here" });
    false
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn installed_protection_must_answer_explicitly() {
        assert!(protection(Err(()), false));
        assert!(!protection(Ok(Err("busy".into())), false));
        let reply = |text: &str| Ok(Ok(text.as_bytes().to_vec()));
        assert!(!protection(reply("invalid"), true));
        assert!(!protection(reply(r#"{"ok":true,"say":"deny"}"#), true));
        assert!(protection(reply(r#"{"ok":true,"say":"unset"}"#), true));
        assert!(protection(reply(r#"{"ok":true,"say":"allow"}"#), true));
        assert!(!protection(reply(r#"{"ok":true,"allowed":false}"#), false));
        assert!(protection(reply(r#"{"ok":true,"allowed":true}"#), false));
    }
}
