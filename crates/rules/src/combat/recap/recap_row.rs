use serde::{Deserialize, Serialize};

use super::RecapSpell;

/// What one person or enemy did.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct RecapRow {
    pub name: String,
    pub total: f32,
    /// The strongest first.
    pub spells: Vec<RecapSpell>,
}
