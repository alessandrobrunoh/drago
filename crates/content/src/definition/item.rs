use serde::{Deserialize, Serialize};

use super::{AttackDef, Stats};
use crate::{CategoryId, ItemId, SpellId, StatusId};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Slot {
    Weapon,
    Helmet,
    Armor,
    Shoes,
    /// The animal to ride: see [`MountDef`].
    Mount,
    /// What makes gathering faster. The weapon stays in hand.
    Tool,
    /// A few potions, ready to drink with their key.
    Potion,
    /// A few portions of a food, ready to eat with their key.
    Food,
}

impl Slot {
    pub const ALL: [Self; 8] = [
        Self::Weapon,
        Self::Helmet,
        Self::Armor,
        Self::Shoes,
        Self::Mount,
        Self::Tool,
        Self::Potion,
        Self::Food,
    ];

    /// Whether what goes there is used up: it stacks, and has no tier.
    pub const fn is_consumable(self) -> bool {
        matches!(self, Self::Potion | Self::Food)
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Weapon => "Arma",
            Self::Helmet => "Elmo",
            Self::Armor => "Armatura",
            Self::Shoes => "Scarpe",
            Self::Mount => "Cavalcatura",
            Self::Tool => "Attrezzo",
            Self::Potion => "Pozione",
            Self::Food => "Cibo",
        }
    }

    /// Name used in saved games. It must never change.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Weapon => "weapon",
            Self::Helmet => "helmet",
            Self::Armor => "armor",
            Self::Shoes => "shoes",
            Self::Mount => "mount",
            Self::Tool => "tool",
            Self::Potion => "potion",
            Self::Food => "food",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|slot| slot.key() == key)
    }

    /// Whether an item for this place can have so many groups of spells: a
    /// weapon has one for each of its three keys, and so do the animals that
    /// fight.
    const fn suits(self, groups: usize) -> bool {
        match self {
            Self::Weapon => groups == MOST_GROUPS,
            Self::Helmet | Self::Armor | Self::Shoes => groups == 1,
            Self::Mount => groups == MOST_GROUPS || groups == 0,
            Self::Tool | Self::Food => groups == 0,
            // The spell that the potion casts, if it casts one.
            Self::Potion => groups <= 1,
        }
    }
}

/// Where a material comes from. Each one has a material for each tier.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[repr(u8)]
pub enum Source {
    Wood,
    Stone,
    Ore,
}

impl Source {
    pub const ALL: [Self; 3] = [Self::Wood, Self::Stone, Self::Ore];

    pub fn name(self) -> &'static str {
        match self {
            Self::Wood => "Legno",
            Self::Stone => "Pietra",
            Self::Ore => "Metallo",
        }
    }
}

/// What a recipe asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Need {
    /// The material of this source, of the same tier as what is crafted.
    Raw(Source),
    /// This item, whatever the tier.
    Exact(ItemId),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ingredient {
    pub need: Need,
    pub count: u8,
}

/// Ingredients of a recipe, at most: the window of the crafters has no room for
/// more.
const MOST_INGREDIENTS: usize = 4;

/// How an animal is, when somebody rides it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MountDef {
    /// Share of the walking speed added: `0.7` means +70%.
    pub speed: f32,
    /// Its own health: it takes the blows in place of the rider.
    pub health: f32,
    /// Seconds to call it from far away.
    pub call: f32,
    /// Kilograms that the rider carries without slowing it down.
    pub carries: f32,
}

/// Groups of spells that an item can have, at most.
pub const MOST_GROUPS: usize = 3;

/// Spells of an item. The player chooses one from each group. The choice is
/// saved with the key of the spell, so their order can change.
pub type SpellGroups = &'static [&'static [SpellId]];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ItemDef {
    pub name: &'static str,
    /// Optional category for a family of related weapons.
    pub category: Option<CategoryId>,
    /// Where it is worn. Materials are not.
    pub slot: Option<Slot>,
    /// From 1 to 3. The three tiers of an item are three items. Animals have
    /// none, and neither do the materials that are not gathered.
    pub tier: Option<u8>,
    /// Item of the first tier from which this one copies what it does not write.
    pub like: Option<ItemId>,
    /// What it adds to whoever wears it.
    pub stats: Stats,
    /// Only for weapons, and for the animals that fight.
    pub attack: Option<AttackDef>,
    /// Only for the slot of the mounts.
    pub mount: Option<MountDef>,
    pub spells: SpellGroups,
    /// For the materials that are gathered, where they come from.
    pub source: Option<Source>,
    /// Only for tools: the material that they gather.
    pub gathers: Option<Source>,
    /// For the materials that are gathered, the lowest tier of the tool that
    /// takes them. Without it bare hands are enough.
    pub needs_tool: Option<u8>,
    /// Status left on who drinks or eats it. The piece is gone.
    pub gives: Option<StatusId>,
    /// What the crafters ask for it. Without a recipe nobody crafts it.
    pub recipe: &'static [Ingredient],
    /// Whether the markets accept it.
    pub tradable: bool,
    /// Whether it never leaves its owner. It stays in hand when they die, and it
    /// disappears when something else takes its place.
    pub bound: bool,
    /// Kilograms of one piece, more than zero.
    pub weight: f32,
}

impl ItemDef {
    /// Without bonuses. Name, slot and spells are always written.
    pub(crate) const PLAIN: Self = Self {
        name: "",
        category: None,
        slot: None,
        tier: None,
        like: None,
        stats: Stats::ZERO,
        attack: None,
        mount: None,
        spells: &[],
        source: None,
        gathers: None,
        needs_tool: None,
        gives: None,
        recipe: &[],
        tradable: true,
        bound: false,
        weight: 0.0,
    };

    pub(crate) const MATERIAL: Self = Self::PLAIN;

    pub(crate) const CONSUMABLE: Self = Self::PLAIN;

    pub(crate) const TOOL: Self = Self {
        slot: Some(Slot::Tool),
        ..Self::PLAIN
    };

    pub(crate) const fn check(&self) {
        assert!(!self.name.is_empty(), "the name is empty");
        assert!(
            self.weight > 0.0,
            "`weight` is in kilograms, greater than zero"
        );
        if let Some(mount) = &self.mount {
            assert!(
                mount.carries > 0.0,
                "a mount `carries` more than zero kilograms"
            );
        }
        assert!(
            matches!(self.slot, Some(Slot::Mount)) == self.mount.is_some(),
            "`mount` goes with `slot = Mount`, and only with it"
        );
        assert!(
            matches!(self.slot, Some(Slot::Tool)) == self.gathers.is_some(),
            "only tools have `gathers`"
        );
        assert!(
            match self.slot {
                Some(Slot::Mount | Slot::Potion | Slot::Food) => self.tier.is_none(),
                Some(_) => matches!(self.tier, Some(1..=3)),
                None => matches!(
                    (self.source, self.tier),
                    (Some(_), Some(1..=3)) | (None, None)
                ),
            },
            "weapons, clothes, tools and gathered materials have a `tier` from 1 to 3, the rest none"
        );
        assert!(
            self.slot.is_none() || self.source.is_none(),
            "only materials have a `source`"
        );
        assert!(
            match self.slot {
                // One or the other.
                Some(Slot::Potion) => self.gives.is_some() == self.spells.is_empty(),
                Some(Slot::Food) => self.gives.is_some(),
                _ => self.gives.is_none(),
            },
            "a potion has `gives` or a spell, a food has `gives`, and nothing else has it"
        );
        if let Some(needed) = self.needs_tool {
            // A tool is made of materials of its own tier: with the same tier
            // here, nobody could ever make the first one.
            assert!(
                self.source.is_some()
                    && needed > 0
                    && matches!(self.tier, Some(tier) if needed < tier),
                "`needs_tool` is only for materials with a `source`, from 1 to the tier below their own"
            );
        }
        assert!(
            match self.slot {
                Some(slot) => slot.suits(self.spells.len()),
                None => self.spells.is_empty(),
            },
            "a weapon needs three groups of spells, helmet, armor and shoes one, a mount three or none, the rest none"
        );
        assert!(
            !self.bound || (!self.tradable && self.slot.is_some() && self.recipe.is_empty()),
            "what is `bound` is worn, nobody crafts it and it needs `tradable = false`"
        );
        self.check_recipe();
        let mut index = 0;
        while index < self.spells.len() {
            assert!(!self.spells[index].is_empty(), "an empty group of spells");
            index += 1;
        }
        assert!(
            (self.spells.len() == MOST_GROUPS) == self.attack.is_some(),
            "weapons and animals that fight need an `attack`, and nothing else has one"
        );
        if let Some(attack) = &self.attack {
            attack.check();
        }
    }

    const fn check_recipe(&self) {
        assert!(
            self.recipe.is_empty() || self.slot.is_some(),
            "a material cannot be crafted"
        );
        assert!(
            self.recipe.len() <= MOST_INGREDIENTS,
            "too many ingredients"
        );
        let mut index = 0;
        while index < self.recipe.len() {
            let ingredient = self.recipe[index];
            assert!(ingredient.count > 0, "an ingredient with a count of zero");
            assert!(
                self.tier.is_some() || matches!(ingredient.need, Need::Exact(_)),
                "`Wood`, `Stone` and `Ore` need the `tier` of what is crafted"
            );
            let mut other = 0;
            while other < index {
                let is_same = match (ingredient.need, self.recipe[other].need) {
                    (Need::Raw(a), Need::Raw(b)) => a as u8 == b as u8,
                    (Need::Exact(a), Need::Exact(b)) => a as u16 == b as u16,
                    _ => false,
                };
                assert!(!is_same, "the same ingredient twice");
                other += 1;
            }
            index += 1;
        }
    }

    /// "Spada 2", where many items are listed together. Each material has a name of
    /// its own already.
    pub fn full_name(&self) -> String {
        match self.tier.filter(|_| self.slot.is_some()) {
            Some(tier) => format!("{} {tier}", self.name),
            None => self.name.to_owned(),
        }
    }

    /// Whether many pieces share one place of the bag: materials and what is used
    /// do, what is worn for good does not.
    pub const fn stacks(&self) -> bool {
        match self.slot {
            Some(slot) => slot.is_consumable(),
            None => true,
        }
    }

    /// Whether it only serves to craft.
    pub const fn is_material(&self) -> bool {
        self.slot.is_none()
    }

    /// Whether it is a potion or a food.
    pub const fn is_consumable(&self) -> bool {
        matches!(self.slot, Some(slot) if slot.is_consumable())
    }

    /// Every spell it can give.
    pub fn all_spells(&self) -> impl Iterator<Item = SpellId> {
        self.spells.iter().flat_map(|group| group.iter().copied())
    }
}
