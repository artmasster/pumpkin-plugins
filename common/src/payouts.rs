//! Optional Basics rewards. The caller commits both the accepted event and the
//! reserved payout before sending it. Basics stores the last receipt by sender
//! and UUID, so never send a different reference while that one is unresolved.
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize, Clone)]
struct Due {
    coins: u32,
    reference: String,
}
#[derive(Default, Serialize, Deserialize, Clone)]
pub struct Payouts {
    sequence: u64,
    pending: BTreeMap<String, Due>,
}
impl Payouts {
    pub fn due(&self, id: &str) -> u32 {
        self.pending.get(id).map_or(0, |p| p.coins)
    }
    pub fn reserve(&mut self, id: &str, coins: u32, now: u64) -> bool {
        if coins == 0 {
            return true;
        }
        if self.pending.contains_key(id) {
            return false;
        }
        let Some(sequence) = self.sequence.checked_add(1) else {
            return false;
        };
        self.sequence = sequence;
        self.pending.insert(
            id.into(),
            Due {
                coins,
                reference: format!("reward-{now}-{sequence}"),
            },
        );
        true
    }
    pub fn valid(&self) -> bool {
        self.pending.iter().all(|(k, p)| {
            crate::game::uuid_of_key(k).is_some()
                && p.coins > 0
                && p.reference.is_ascii()
                && !p.reference.is_empty()
                && p.reference.len() <= 100
        })
    }
}
pub fn supported(id: &str) -> bool {
    crate::ipc("basics", &serde_json::json!({"kind":"supports_receipts","uuid":id}))
        .is_some_and(|a| a["ok"] == true && a["support"] == 1)
}
pub fn pay<T: Clone + Serialize>(
    book: &mut T,
    get: fn(&mut T) -> &mut Payouts,
    file: &str,
    id: &str,
    name: &str,
) -> bool {
    let Some(due) = get(book).pending.get(id) else {
        return true;
    };
    if !supported(id) || !crate::game::money::settle(name, id, f64::from(due.coins), &due.reference) {
        return false;
    }
    let mut next = book.clone();
    get(&mut next).pending.remove(id);
    // A failed final save leaves the old receipt on disk and in memory.
    crate::kit::commit(book, next, file, false).is_ok()
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_receipt_even_if_rewards_retry_after_restart() {
        let mut p = Payouts::default();
        let key = "12345678901234567890123456789012";
        assert!(p.reserve(key, 30, 50));
        assert!(p.valid());
        let mut p: Payouts = serde_json::from_str(&serde_json::to_string(&p).unwrap()).unwrap();
        assert!(!p.reserve(key, 25, 51));
        assert_eq!(p.pending[key].reference, "reward-50-1");
        assert_eq!(p.due(key), 30);
        p.pending.remove(key);
        assert!(p.reserve(key, 25, 50));
        assert_eq!(p.pending[key].reference, "reward-50-2");
    }
}
