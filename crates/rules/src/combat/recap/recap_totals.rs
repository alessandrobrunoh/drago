use serde::{Deserialize, Serialize};

/// The sums of a fight.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct RecapTotals {
    pub taken: f32,
    /// Stopped by the shields.
    pub shielded: f32,
    /// Stopped by the defences.
    pub stopped: f32,
    pub healed: f32,
    pub dealt: f32,
}

impl RecapTotals {
    pub(super) fn add(&mut self, other: &Self) {
        self.taken += other.taken;
        self.shielded += other.shielded;
        self.stopped += other.stopped;
        self.healed += other.healed;
        self.dealt += other.dealt;
    }
}
