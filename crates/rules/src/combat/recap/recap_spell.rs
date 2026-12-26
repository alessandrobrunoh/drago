use serde::{Deserialize, Serialize};

use crate::combat::effects::Cause;

/// What one opponent did with one spell.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecapSpell {
    pub cause: Cause,
    pub total: f32,
    pub hits: u16,
    /// Seconds before the fall and blows in that second, the oldest first.
    pub moments: Vec<(u8, u16)>,
}
