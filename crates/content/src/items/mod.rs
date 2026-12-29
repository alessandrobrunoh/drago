//! What can be held, worn, ridden or used to craft. Each file has the three
//! tiers of an item, or something without tiers, such as an animal.

use crate::{
    ItemId, NpcId, Rune,
    definition::{Need, Source},
};

pub mod armors;
pub mod consumables;
pub mod helmets;
pub mod materials;
pub mod mounts;
pub mod runes;
pub mod shoes;
pub mod tools;
pub mod weapons;

/// Tiers of weapons, clothes, tools and materials.
pub const TIERS: u8 = 3;

impl ItemId {
    /// Pieces dropped by small enemies.
    pub const PLATE: [Self; 3] = [Self::PlateHelmet, Self::PlateArmor, Self::PlateBoots];

    /// Pieces that can appear in the chest next to the scales.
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

    /// Every tier of the same item, from the first one.
    pub fn tiers(self) -> impl Iterator<Item = Self> {
        let first = self.first_tier();
        let mut tiers: Vec<_> = Self::ALL
            .into_iter()
            .filter(|other| other.first_tier() == first)
            .collect();
        tiers.sort_unstable_by_key(|item| item.def().tier);
        tiers.into_iter()
    }

    /// The material gathered from a source of this tier.
    pub const fn material(source: Source, tier: u8) -> Option<Self> {
        let mut index = 0;
        while index < Self::ALL.len() {
            let item = Self::ALL[index];
            if let (Some(own), Some(level)) = (item.def().source, item.def().tier)
                && own as u16 == source as u16
                && level == tier
            {
                return Some(item);
            }
            index += 1;
        }
        None
    }

    /// Whether it has a recipe.
    pub const fn is_craftable(self) -> bool {
        !self.def().recipe.is_empty()
    }

    /// Whether this crafter can make it. Who asks for nothing gives the animals
    /// and what is used too, to try them: they have no recipe. Who sells has only
    /// what it sells.
    pub fn is_made_by(self, crafter: NpcId) -> bool {
        // Oreste gives runic weapons and loose runes only to try them.
        if crafter == NpcId::FreeCrafter && (self.is_runic() || Rune::from_item(self).is_some()) {
            return cfg!(debug_assertions);
        }
        let crafter = crafter.def();
        if !crafter.sells.is_empty() {
            return crafter.price(self).is_some();
        }
        let is_for_trial = self.def().mount.is_some() || self.def().is_consumable();
        crafter.is_crafter() && (self.is_craftable() || (crafter.is_free && is_for_trial))
    }

    /// What this crafter can make: only the first tier of each item. The others
    /// are in [`Self::tiers`].
    pub fn made_by(crafter: NpcId) -> impl Iterator<Item = Self> {
        Self::ALL
            .into_iter()
            .filter(move |item| item.is_made_by(crafter) && item.def().like.is_none())
    }

    /// Materials to craft it, each one with its count. Empty if nobody can.
    pub fn recipe(self) -> impl Iterator<Item = (Self, u32)> {
        let def = self.def();
        def.recipe.iter().map(move |ingredient| {
            let item = match ingredient.need {
                Need::Exact(item) => item,
                Need::Raw(source) => def
                    .tier
                    .and_then(|tier| Self::material(source, tier))
                    .expect("checked by the build"),
            };
            (item, u32::from(ingredient.count))
        })
    }
}

/// What each definition cannot check on its own.
const _: () = {
    let mut gathered = 0;
    let mut index = 0;
    while index < ItemId::ALL.len() {
        let item = ItemId::ALL[index];
        gathered += item.def().source.is_some() as usize;
        let mut place = 0;
        while place < item.def().recipe.len() {
            if let Need::Exact(other) = item.def().recipe[place].need {
                assert!(other as u16 != item as u16, "an item asks for itself");
                assert!(
                    other.def().is_material(),
                    "a recipe can ask only for materials"
                );
            }
            place += 1;
        }
        index += 1;
    }
    assert!(
        gathered == Source::ALL.len() * TIERS as usize,
        "one material for each source and tier"
    );
    let mut npc = 0;
    while npc < NpcId::ALL.len() {
        let sells = NpcId::ALL[npc].def().sells;
        let mut place = 0;
        while place < sells.len() {
            let item = sells[place].0.def();
            assert!(!item.bound, "nobody sells what is `bound`");
            assert!(!item.stacks(), "nobody sells materials at a fixed price");
            assert!(
                item.like.is_none(),
                "only the first tier can be sold at a fixed price"
            );
            place += 1;
        }
        npc += 1;
    }
    let mut source = 0;
    while source < Source::ALL.len() {
        let mut tier = 1;
        while tier <= TIERS {
            assert!(
                ItemId::material(Source::ALL[source], tier).is_some(),
                "a source without the material of one tier"
            );
            tier += 1;
        }
        source += 1;
    }
};
