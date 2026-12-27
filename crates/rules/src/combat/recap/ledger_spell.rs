use crate::combat::effects::Cause;

/// What one opponent did with one spell, second by second.
#[derive(Clone, Debug)]
pub(super) struct LedgerSpell {
    pub cause: Cause,
    /// Second, damage and blows in it.
    pub seconds: Vec<(u32, f32, u16)>,
}

impl LedgerSpell {
    pub fn add(&mut self, second: u32, amount: f32) {
        match self.seconds.last_mut() {
            Some((last, total, hits)) if *last == second => {
                *total += amount;
                *hits = hits.saturating_add(1);
            }
            _ => self.seconds.push((second, amount, 1)),
        }
    }
}
