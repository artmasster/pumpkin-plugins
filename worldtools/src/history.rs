//! Bounded edit history shared by normal completion, cancellation and partial undo.
use crate::geo::P;

pub type Blocks = Vec<(P, u16)>;

#[derive(Debug)]
struct Edit {
    dim: String,
    blocks: Blocks,
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action { New, Undo, Redo }

#[derive(Debug, PartialEq, Eq)]
pub enum Refused { Empty, WrongWorld, TooLarge(usize) }

#[derive(Default)]
pub struct History {
    undo: Vec<Edit>,
    redo: Vec<Edit>,
}

impl History {
    /// A failed request must never consume the top record, e.g. after a reload
    /// with a smaller max-blocks or an attempt from a different world.
    pub fn take(&mut self, undo: bool, dim: &str, max_blocks: usize) -> Result<Blocks, Refused> {
        let stack = if undo { &mut self.undo } else { &mut self.redo };
        let edit = stack.last().ok_or(Refused::Empty)?;
        if edit.dim != dim {
            return Err(Refused::WrongWorld);
        }
        if edit.blocks.len() > max_blocks {
            return Err(Refused::TooLarge(edit.blocks.len()));
        }
        stack.pop().map(|e| e.blocks).ok_or(Refused::Empty)
    }

    /// Keep the inverse of completed changes on the opposite stack. Positions
    /// skipped in unloaded chunks and any unprocessed tail are still pending.
    pub fn finish(&mut self, action: Action, dim: &str, changed: Blocks, pending: Blocks, limits: (usize, usize)) {
        if !pending.is_empty() && action != Action::New {
            let stack = if action == Action::Undo { &mut self.undo } else { &mut self.redo };
            stack.push(Edit { dim: dim.to_owned(), blocks: pending });
        }
        if !changed.is_empty() {
            if action == Action::New {
                self.redo.clear();
            }
            let stack = if action == Action::Undo { &mut self.redo } else { &mut self.undo };
            stack.push(Edit { dim: dim.to_owned(), blocks: changed });
        }
        for stack in [&mut self.undo, &mut self.redo] {
            // Always keep the most recent step intact, even if it alone exceeds history-blocks.
            while stack.len() > limits.0.max(1)
                || (stack.len() > 1 && stack.iter().map(|e| e.blocks.len()).sum::<usize>() > limits.1)
            {
                stack.remove(0);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn blocks(n: i32) -> Blocks {
        (0..n).map(|i| ((i, 100, 0), 4)).collect()
    }

    #[test]
    fn a_refusal_preserves_history() {
        let mut h = History::default();
        h.finish(Action::New, "world", blocks(3), vec![], (1, 5));
        assert_eq!(h.take(true, "nether", 3), Err(Refused::WrongWorld));
        assert_eq!(h.take(true, "world", 2), Err(Refused::TooLarge(3)));
        assert_eq!(h.take(true, "world", 3), Ok(blocks(3)));
    }

    #[test]
    fn partial_undo_and_redo_preserve_both_directions() {
        let mut h = History::default();
        let done = blocks(2);
        let remain = vec![((2, 100, 0), 7)];
        h.finish(Action::Undo, "w", done.clone(), remain.clone(), (5, 10));
        assert_eq!(h.take(true, "w", 10), Ok(remain.clone()));
        assert_eq!(h.take(false, "w", 10), Ok(done.clone()));
        h.finish(Action::Redo, "w", remain.clone(), done.clone(), (5, 10));
        assert_eq!(h.take(true, "w", 10), Ok(remain));
        assert_eq!(h.take(false, "w", 10), Ok(done));
    }

    #[test]
    fn new_edits_clear_redo_and_bound_cancelled_history() {
        let mut h = History::default();
        h.finish(Action::Undo, "w", blocks(2), vec![], (3, 4));
        h.finish(Action::New, "w", vec![], vec![], (3, 4));
        assert_eq!(h.redo.len(), 1);
        for _ in 0..8 {
            h.finish(Action::New, "w", blocks(2), vec![], (3, 4));
        }
        assert_eq!(h.undo.len(), 2);
        assert_eq!(h.take(false, "w", 20), Err(Refused::Empty));
    }
}
