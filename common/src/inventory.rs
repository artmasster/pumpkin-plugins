//! Inventory operations that can be checked without a running server.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Slot {
    Empty,
    Matching(u8),
    Other,
}

/// Compute final counts, topping up existing stacks before using empty slots.
/// For earned rewards a partial fit must not change a single slot.
pub fn fill(slots: &[Slot], max: u8, count: u32, partial: bool) -> (Vec<(usize, u8)>, u32) {
    let mut left = count;
    let mut changes = Vec::new();
    for empty in [false, true] {
        for (slot, have) in slots.iter().enumerate() {
            if left == 0 {
                return (changes, 0);
            }
            let n = match (empty, have) {
                (false, Slot::Matching(n)) => *n,
                (true, Slot::Empty) => 0,
                _ => continue,
            };
            let add = u32::from(max.saturating_sub(n)).min(left);
            if add > 0 {
                changes.push((slot, n + add as u8));
                left -= add;
            }
        }
    }
    if left > 0 && !partial { (Vec::new(), count) } else { (changes, left) }
}

#[derive(Debug, PartialEq, Eq)]
pub enum DeliveryError {
    Full,
    Unavailable(String),
    Missing(String, u32),
    Payment,
}

impl DeliveryError {
    pub fn message(&self, th: bool) -> String {
        match (self, th) {
            (Self::Full, true) => "&cกระเป๋ามีที่ไม่พอ จัดช่องว่างแล้วลองใหม่".into(),
            (Self::Full, false) => "&cNot enough inventory space. Make room and try again.".into(),
            (Self::Unavailable(item), true) => format!("&cยังให้ {item} ไม่ได้ กรุณาลองใหม่หรือแจ้งผู้ดูแล"),
            (Self::Unavailable(item), false) => format!("&cCannot deliver {item}. Try again or tell an admin."),
            (Self::Missing(item, n), true) => format!("&cยังขาด {} อีก {n} ชิ้น", item.trim_start_matches("minecraft:")),
            (Self::Missing(item, n), false) => format!("&cYou still need {n} more {}", item.trim_start_matches("minecraft:")),
            (Self::Payment, true) => "&cยังจ่ายเงินรางวัลไม่ได้ กรุณาลองใหม่หรือแจ้งผู้ดูแล".into(),
            (Self::Payment, false) => "&cPayment is unavailable. Try again or tell an admin.".into(),
        }
    }
}

/// CustomItems may return a successful IPC message even when a stack did
/// not fit. A missing or malformed answer cannot confirm a transfer.
pub fn confirmed(reply: Option<&serde_json::Value>, item: &str) -> Result<(), DeliveryError> {
    let Some(v) = reply.filter(|v| v.get("ok").and_then(serde_json::Value::as_bool) == Some(true)) else {
        return Err(DeliveryError::Unavailable(item.to_owned()));
    };
    match v.get("left").and_then(serde_json::Value::as_u64) {
        Some(0) => Ok(()),
        Some(_) => Err(DeliveryError::Full),
        None => Err(DeliveryError::Unavailable(item.to_owned())),
    }
}

/// The inventory can be restored. An external payment cannot, so it is last.
pub fn exchange(
    costs: &[(&str, u32)],
    grants: &[(&str, u32)],
    amount: f64,
    mut take: impl FnMut(&str, u32) -> u32,
    mut give: impl FnMut(&str, u32) -> Result<(), DeliveryError>,
    pay: impl FnOnce(f64) -> bool,
    restore: impl FnOnce(),
) -> Result<(), DeliveryError> {
    if !amount.is_finite() || amount < 0.0 {
        return Err(DeliveryError::Payment);
    }
    let work = || {
        for &(item, n) in costs {
            let missing = take(item, n);
            if missing > 0 {
                return Err(DeliveryError::Missing(item.to_owned(), missing));
            }
        }
        for &(item, n) in grants {
            if n > 0 {
                give(item, n)?;
            }
        }
        if amount > 0.0 && !pay(amount) {
            return Err(DeliveryError::Payment);
        }
        Ok(())
    };
    let result = work();
    if result.is_err() {
        restore();
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::Cell;
    use Slot::*;

    #[test]
    fn plans_full_stacks_and_exact_fits_first() {
        let slots = [Empty, Other, Matching(61), Matching(63)];
        assert_eq!(fill(&slots, 64, 66, false), (vec![(2, 64), (3, 64), (0, 62)], 0));
        assert_eq!(fill(&slots, 64, 69, false), (vec![], 69));
        assert_eq!(fill(&slots, 64, 69, true).1, 1);
        assert_eq!(fill(&[Matching(15)], 16, 1, false), (vec![(0, 16)], 0));
        assert_eq!(fill(&[Empty], 1, 2, false), (vec![], 2));
        assert_eq!(fill(&[Matching(63), Empty], 16, 1, false), (vec![(1, 1)], 0));
        assert_eq!(fill(&[], 64, 0, false), (vec![], 0));
    }

    #[test]
    fn ipc_requires_complete_delivery() {
        use serde_json::json;
        assert_eq!(confirmed(Some(&json!({"ok":true, "left":0})), "ruby"), Ok(()));
        assert_eq!(confirmed(Some(&json!({"ok":true, "left":1})), "ruby"), Err(DeliveryError::Full));
        for bad in [json!({"ok":true}), json!({"left":0}), json!({"ok":false,"left":0}), json!({})] {
            assert!(confirmed(Some(&bad), "ruby").is_err());
        }
        assert!(confirmed(None, "ruby").is_err());
    }

    #[test]
    fn failed_cost_reward_or_payment_rolls_back_once() {
        for stop in [1, 2, 3, 4] {
            let count = Cell::new(2);
            let restores = Cell::new(0);
            let paid = Cell::new(false);
            let result = exchange(&[("seed", 1), ("seed", 1)], &[("a", 1), ("b", 1)], 5.0,
                |_, _| {
                    count.set(count.get() - 1);
                    u32::from(stop == 1 && count.get() == 0)
                },
                |name, _| {
                    count.set(count.get() + 1);
                    if stop == 2 && name == "b" { Err(DeliveryError::Full) } else { Ok(()) }
                },
                |_| { paid.set(true); stop == 4 },
                || { restores.set(restores.get() + 1); count.set(2); },
            );
            assert_eq!(result.is_ok(), stop == 4);
            assert_eq!(restores.get(), i32::from(stop != 4));
            assert_eq!(paid.get(), stop >= 3);
            assert_eq!(count.get(), 2);
        }
    }
}
