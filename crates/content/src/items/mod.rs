//! What can be held, worn or ridden.

use crate::ItemId;

pub mod armors;
pub mod helmets;
pub mod mounts;
pub mod shoes;
pub mod weapons;

impl ItemId {
    /// Pieces dropped by small enemies.
    pub const PLATE: [Self; 3] = [Self::PlateHelmet, Self::PlateArmor, Self::PlateBoots];

    /// Pieces that can appear in the chest next to the spear.
    pub const PIECES: [Self; 6] = [
        Self::LeatherHelmet,
        Self::PlateHelmet,
        Self::LeatherJacket,
        Self::PlateArmor,
        Self::LeatherBoots,
        Self::PlateBoots,
    ];
}
