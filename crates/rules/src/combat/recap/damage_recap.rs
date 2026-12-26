use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{RecapReader, RecapRow, RecapTotals};
use crate::combat::effects::Cause;

/// The recap of who is down, seen only by them.
#[derive(Component, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[require(RecapReader)]
pub struct DamageRecap {
    /// From the most damage.
    pub rows: Vec<RecapRow>,
    /// Damage of those without a row.
    pub others: f32,
    pub totals: RecapTotals,
    /// Row and spell of the blow that took the last health.
    pub last_blow: Option<(u8, Cause)>,
    /// Who finished the player on the ground.
    pub finisher: Option<String>,
}

impl DamageRecap {
    /// Who is to blame for the death.
    pub fn killer(&self) -> Option<&str> {
        let last = || {
            let (row, _) = self.last_blow?;
            Some(self.rows.get(usize::from(row))?.name.as_str())
        };
        self.finisher.as_deref().or_else(last)
    }
}
