//! Why a service of the city on runes and wear says no.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceRefusal {
    NoGold,
    FullBag,
    /// The rune or the item is not where the person says.
    NoItem,
    /// Only runic weapons take a rune, and only one that has it can change it.
    WrongWeapon,
    /// Below 15% a rune would break at once: repair first.
    TooWorn,
    /// There is nothing to repair.
    NotWorn,
}
