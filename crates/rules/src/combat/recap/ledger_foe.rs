use bevy::prelude::*;

use super::ledger_spell::LedgerSpell;

/// Who hurt a player during a fight.
#[derive(Clone, Debug)]
pub(super) struct LedgerFoe {
    pub author: Entity,
    /// Kept from the first blow: later who struck may be gone.
    pub name: String,
    pub is_player: bool,
    pub spells: Vec<LedgerSpell>,
}
