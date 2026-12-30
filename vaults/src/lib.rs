//! Vaults for Pumpkin. Personal item storage with a protected transfer journal.

#![cfg(any(test, target_family = "wasm"))]
mod plugin;

use mcsv_common::stack::Plain;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
#[serde(default, rename_all = "kebab-case")]
struct Config {
    language: String,
    slots: u8,
}
impl Default for Config {
    fn default() -> Self {
        Self {
            language: "th".into(),
            slots: 27,
        }
    }
}
const MAX: u8 = 108;

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
struct Transfer {
    deposit: bool,
    cell: u8,
    slot: u8,
    stack: Plain,
}
#[derive(Clone, Debug, Serialize, Deserialize, Default, PartialEq)]
struct Vault {
    items: BTreeMap<u8, Plain>,
    pending: Option<Transfer>,
}
impl Vault {
    fn free(&self, slots: u8) -> Option<u8> {
        (1..=slots.min(MAX)).find(|i| !self.items.contains_key(i))
    }
    fn valid(&self) -> bool {
        self.items.iter().all(|(i, v)| (1..=MAX).contains(i) && v.valid())
            && self.pending.as_ref().is_none_or(|m| {
                m.slot < 36
                    && (1..=MAX).contains(&m.cell)
                    && m.stack.valid()
                    && if m.deposit {
                        m.slot <= 8 && !self.items.contains_key(&m.cell)
                    } else {
                        self.items.get(&m.cell) == Some(&m.stack)
                    }
            })
    }
    /// Prefer the slot in the same player snapshot. A mismatch is never
    /// permission to generate a replacement or delete an unrelated item.
    fn resolve(&mut self, observed: Option<&Plain>) -> Result<bool, ()> {
        if !self.valid() {
            return Err(());
        }
        let tx = self.pending.as_ref().ok_or(())?;
        if observed.is_some_and(|s| *s != tx.stack) {
            return Err(());
        }
        let applied = tx.deposit == observed.is_none();
        if applied {
            if tx.deposit {
                self.items.insert(tx.cell, tx.stack.clone());
            } else {
                self.items.remove(&tx.cell);
            }
        }
        self.pending = None;
        Ok(applied)
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    fn sample() -> Plain {
        Plain {
            item: "redstone".into(),
            count: 55,
        }
    }
    fn prepared(deposit: bool) -> Vault {
        let mut v = Vault::default();
        if !deposit {
            v.items.insert(5, sample());
        }
        v.pending = Some(Transfer {
            deposit,
            cell: 5,
            slot: 3,
            stack: sample(),
        });
        serde_json::from_str(&serde_json::to_string(&v).unwrap()).unwrap()
    }
    #[test]
    fn each_snapshot_preserves_exactly_one_copy() {
        for deposit in [true, false] {
            for moved in [true, false] {
                let mut v = prepared(deposit);
                let in_inventory = deposit != moved;
                let stack = sample();
                assert_eq!(v.resolve(in_inventory.then_some(&stack)), Ok(moved));
                assert_eq!(v.items.contains_key(&5), !in_inventory);
                assert!(v.pending.is_none());
                assert_eq!(v.resolve(None), Err(()));
            }
        }
    }
    #[test]
    fn unexpected_item_or_bad_slot_is_left_untouched() {
        let mut v = prepared(false);
        let other = Plain {
            item: "gold_ingot".into(),
            count: 55,
        };
        assert_eq!(v.resolve(Some(&other)), Err(()));
        assert_eq!(v, prepared(false));
        v.pending.as_mut().unwrap().slot = 42;
        assert_eq!(v.resolve(None), Err(()));
        assert!(v.pending.is_some());
    }
    #[test]
    fn decreasing_limit_preserves_existing_stacks() {
        let v = Vault {
            items: BTreeMap::from([(1, sample()), (5, sample())]),
            pending: None,
        };
        assert_eq!(v.free(1), None);
        assert_eq!(v.free(2), Some(2));
        assert!(v.valid() && v.items.contains_key(&5));
        assert!(serde_json::to_vec(&v).unwrap().len() < 512)
    }
}
