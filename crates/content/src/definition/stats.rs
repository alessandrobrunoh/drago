use serde::{Deserialize, Serialize};

/// The values of a character. In an item they are what it adds.
///
/// In the attributes these names are written next to the others: the macro
/// knows them and puts them here.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Stats {
    pub health: f32,
    /// Share of the maximum health that comes back each second in peace.
    pub health_regen: f32,
    pub mana: f32,
    /// Mana that comes back each second while fighting. In peace it is faster.
    pub mana_regen: f32,
    /// Multiplies the damage dealt. In an item `0.1` means +10%.
    pub damage: f32,
    /// Multiplies the healing and the shields given.
    pub healing: f32,
    pub physical_defence: f32,
    pub magic_defence: f32,
    /// Tiles per second. In an item, share of the walking speed added.
    pub speed: f32,
    /// Multiplies the blows of the auto attack in a second.
    pub attack_speed: f32,
    /// Multiplies how much damage and healing make enemies look for who does
    /// them.
    pub threat: f32,
    /// Share of the defence of who is hit that the blows ignore.
    pub penetration: f32,
}

impl Stats {
    pub const ZERO: Self = Self {
        health: 0.0,
        health_regen: 0.0,
        mana: 0.0,
        mana_regen: 0.0,
        damage: 0.0,
        healing: 0.0,
        physical_defence: 0.0,
        magic_defence: 0.0,
        speed: 0.0,
        attack_speed: 0.0,
        threat: 0.0,
        penetration: 0.0,
    };

    /// What every character starts from, unless its attribute says otherwise.
    pub(crate) const BASE: Self = Self {
        damage: 1.0,
        healing: 1.0,
        physical_defence: 10.0,
        magic_defence: 10.0,
        attack_speed: 1.0,
        threat: 1.0,
        ..Self::ZERO
    };

    /// These values of a character with those of an item on top.
    pub fn wearing(self, item: &Self) -> Self {
        Self {
            health: self.health + item.health,
            health_regen: self.health_regen + item.health_regen,
            mana: self.mana + item.mana,
            mana_regen: self.mana_regen + item.mana_regen,
            damage: self.damage + item.damage,
            healing: self.healing + item.healing,
            physical_defence: self.physical_defence + item.physical_defence,
            magic_defence: self.magic_defence + item.magic_defence,
            // Always a share of the speed without items.
            speed: self.speed + item.speed * crate::ActorKind::Player.def().stats.speed,
            attack_speed: self.attack_speed + item.attack_speed,
            threat: self.threat + item.threat,
            penetration: self.penetration + item.penetration,
        }
    }
}
