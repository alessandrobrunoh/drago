//! What the rarity and the wear of an item change in what it does.

use std::sync::LazyLock;

use bevy::platform::collections::HashMap;
use drago_content::definition::{AttackDef, ItemDef, Slot, Stats};

use super::{
    catalog::{ItemId, Rune},
    durability::{FULL, RUNE_BREAKS, SPENT},
    inventory::Item,
    rarity::Rarity,
};

impl Item {
    /// Whether it is a weapon or a piece of clothing with a tier: only these
    /// come out better or worse.
    pub fn has_rarity(&self) -> bool {
        let def = self.def();
        def.tier.is_some() && is_gear(def)
    }

    /// Whether it wears out. What is bound does not: nobody could get another.
    pub fn has_wear(&self) -> bool {
        let def = self.def();
        !def.bound && is_gear(def)
    }

    /// Too worn to do anything, until it is repaired.
    pub fn is_spent(&self) -> bool {
        self.has_wear() && self.durability <= SPENT
    }

    /// The rune that works. A broken one stays on the weapon, and does nothing.
    pub fn active_rune(&self) -> Option<Rune> {
        self.rune
            .filter(|_| self.id.is_runic() && !self.rune_broken && !self.is_spent())
    }

    /// Whether it is as it was made, without wear and without a rune. Only such
    /// an item answers a request of the market.
    pub fn is_untouched(&self) -> bool {
        self.durability >= FULL && self.rune.is_none() && !self.rune_broken
    }

    /// What it adds to who wears it: nothing when it is spent.
    pub fn stats(&self) -> Stats {
        if self.is_spent() {
            return Stats::ZERO;
        }
        let own = self.def().stats;
        let Some((from, to)) = self.step() else {
            return own;
        };
        let (from, to) = (from.stats, to.stats);
        let raise = |own: f32, from: f32, to: f32| own + (to - from).max(0.0) * self.rarity.share();
        Stats {
            health: raise(own.health, from.health, to.health),
            health_regen: raise(own.health_regen, from.health_regen, to.health_regen),
            mana: raise(own.mana, from.mana, to.mana),
            mana_regen: raise(own.mana_regen, from.mana_regen, to.mana_regen),
            damage: raise(own.damage, from.damage, to.damage),
            healing: raise(own.healing, from.healing, to.healing),
            physical_defence: raise(
                own.physical_defence,
                from.physical_defence,
                to.physical_defence,
            ),
            magic_defence: raise(own.magic_defence, from.magic_defence, to.magic_defence),
            speed: raise(own.speed, from.speed, to.speed),
            attack_speed: raise(own.attack_speed, from.attack_speed, to.attack_speed),
            threat: raise(own.threat, from.threat, to.threat),
            // It does not change with the rarity.
            penetration: own.penetration,
        }
    }

    /// Its auto attack: none when it is spent.
    pub fn attack(&self) -> Option<AttackDef> {
        if self.is_spent() {
            return None;
        }
        let mut attack = self.def().attack?;
        if let Some((from, to)) = self.step()
            && let (Some(from), Some(to)) = (from.attack, to.attack)
        {
            attack.damage += (to.damage - from.damage).max(0.0) * self.rarity.share();
        }
        Some(attack)
    }

    /// Takes away some durability, never going below [`SPENT`]. Too low, the
    /// rune breaks for good.
    pub fn wear(&mut self, amount: u16) {
        if !self.has_wear() {
            return;
        }
        self.durability = self.durability.saturating_sub(amount).max(SPENT);
        self.rune_broken |= self.rune.is_some() && self.durability < RUNE_BREAKS;
    }

    /// The two tiers whose difference the rarity of this item is made of: its
    /// own and the next one, or the two before for the last tier.
    fn step(&self) -> Option<(&'static ItemDef, &'static ItemDef)> {
        if self.rarity == Rarity::Normal || !self.has_rarity() {
            return None;
        }
        let tier = self.def().tier?;
        let first = self.id.first_tier();
        let of = |wanted: u8| tiers().get(&(first, wanted)).map(|item| item.def());
        match of(tier + 1) {
            Some(next) => Some((self.def(), next)),
            None => Some((of(tier.checked_sub(1)?)?, self.def())),
        }
    }
}

/// Every item with a tier, by its first tier and its own. The values of the
/// players are read at every step: the catalog is searched only once.
fn tiers() -> &'static HashMap<(ItemId, u8), ItemId> {
    static TIERS: LazyLock<HashMap<(ItemId, u8), ItemId>> = LazyLock::new(|| {
        ItemId::ALL
            .into_iter()
            .filter_map(|item| Some(((item.first_tier(), item.def().tier?), item)))
            .collect()
    });
    &TIERS
}

fn is_gear(def: &ItemDef) -> bool {
    matches!(
        def.slot,
        Some(Slot::Weapon | Slot::Helmet | Slot::Armor | Slot::Shoes)
    )
}
