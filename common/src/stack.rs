//! Bounded, ordinary Minecraft stacks for consent-based transfers. Never strip
//! components, merge stacks or silently convert custom items to basic items.
use crate::{game, kit::msg};
use pumpkin_plugin_api::{ItemStack, common::GameMode, player::Player};
use serde::{Deserialize, Serialize};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Plain {
    pub item: String,
    pub count: u8,
}
impl Plain {
    pub fn valid(&self) -> bool {
        (1..=99).contains(&self.count)
            && !self.item.is_empty()
            && self.item.len() <= 96
            && self.item != "air"
            && self
                .item
                .bytes()
                .all(|ch| ch.is_ascii_lowercase() || ch.is_ascii_digit() || ch == b'_')
    }
    pub fn describe(&self) -> String {
        format!("{} × {}", self.item, self.count)
    }
    pub fn from_item(stack: &ItemStack) -> Option<Self> {
        if game::is_empty_stack(stack) || !game::is_plain(stack) || stack.get_count() > stack.get_max_count() {
            return None;
        }
        let data = Self {
            item: game::kind_of(stack).strip_prefix("minecraft:")?.to_owned(),
            count: stack.get_count(),
        };
        data.valid().then_some(data)
    }
    pub fn build(&self) -> Option<ItemStack> {
        if !self.valid() {
            return None;
        }
        let item = ItemStack::new(&format!("minecraft:{}", self.item), self.count);
        (Self::from_item(&item).as_ref() == Some(self)).then_some(item)
    }
}
pub fn may_transfer(p: &Player) -> bool {
    matches!(p.get_gamemode(), GameMode::Survival | GameMode::Adventure) && crate::travel::can_move(p)
}
pub fn ordinary(th: bool) -> String {
    msg(
        th,
        "ถือของปกติที่ไม่ตั้งชื่อ ไม่มีเอฟเฟกต์หรือข้อมูลพิเศษ",
        "Hold an ordinary unmodified stack with no custom data.",
    )
}
pub fn read(p: &Player, slot: u8) -> Result<Option<Plain>, String> {
    if slot >= 36 {
        return Err("Invalid inventory slot".into());
    }
    p.get_inventory_item(slot)
        .filter(|item| !game::is_empty_stack(item))
        .map(|item| Plain::from_item(&item).ok_or_else(|| "Unsupported item".to_owned()))
        .transpose()
}
pub fn held(p: &Player, th: bool) -> Result<(u8, Plain), String> {
    let slot = p.get_selected_slot();
    let stack = read(p, slot).ok().flatten().ok_or_else(|| ordinary(th))?;
    if slot > 8 || stack.build().is_none() {
        return Err(ordinary(th));
    }
    Ok((slot, stack))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_vanilla_names_and_bounded_counts() {
        for (name, n, ok) in [
            ("air", 1, false),
            ("gold_ingot", 64, true),
            ("custom:gem", 1, false),
            ("book|bad", 1, false),
            ("apple", 0, false),
            ("apple", 255, false),
        ] {
            assert_eq!(
                Plain {
                    item: name.into(),
                    count: n
                }
                .valid(),
                ok
            )
        }
    }
}
