//! What can be held, worn or ridden. Each file has the three tiers of an item,
//! or an animal, which has none.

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
    pub const PIECES: [Self; 9] = [
        Self::LeatherHelmet,
        Self::PlateHelmet,
        Self::ClothHood,
        Self::LeatherJacket,
        Self::PlateArmor,
        Self::ClothRobe,
        Self::LeatherBoots,
        Self::PlateBoots,
        Self::ClothSandals,
    ];

    /// The first tier of the same item, itself included.
    pub fn first_tier(self) -> Self {
        self.def().like.unwrap_or(self)
    }
}
