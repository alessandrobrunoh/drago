//! Who is fighting, and the health that comes back in peace.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    damage::{Dead, Health},
    definition::Side,
    pvp_fight::PvpFight,
    stats::Sheet,
};
use crate::{
    actors::Faction,
    config::{COMBAT_TIME, MOUNT_REGEN},
    mounts::{Riding, Wounds},
};

/// Something reached a character. Only for the rules: clients receive
/// [`super::cast::CombatEvent`], which does not always say who the author is.
#[derive(Message, Clone, Copy, Debug)]
pub struct Blow {
    /// It may be gone, when a status is still working.
    pub author: Entity,
    pub target: Entity,
    pub side: Side,
    /// Health really taken away and given back.
    pub lost: f32,
    pub restored: f32,
    /// Threat of the spell itself: see [`super::definition::SpellDef::threat`].
    pub threat: f32,
}

/// The character gave or took a blow a short time ago: health does not come
/// back, mana is slower, and a player cannot change spells and equipment.
#[derive(Component, Clone, Copy, Debug, Serialize, Deserialize)]
pub struct InCombat {
    /// Seconds before the fight ends. They run on each computer, without
    /// marking a change: see [`crate::net`].
    left: f32,
}

impl Default for InCombat {
    /// Right after a blow.
    fn default() -> Self {
        Self { left: COMBAT_TIME }
    }
}

impl InCombat {
    /// Seconds before the fight ends, without other blows.
    pub fn remaining(&self) -> f32 {
        self.left.max(0.0)
    }
}

/// What the server remembers about the fights of a character.
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Fight {
    /// Seconds since health came back for the last time.
    rest: f32,
    /// Who hurt the character last, until the fight ends.
    pub foe: Option<Entity>,
}

pub(crate) fn remember_blows(
    mut commands: Commands,
    mut blows: MessageReader<Blow>,
    mut characters: Query<&mut Fight, Without<Dead>>,
    factions: Query<&Faction>,
) {
    let is_player = |who| {
        factions
            .get(who)
            .is_ok_and(|faction| *faction == Faction::Player)
    };
    for blow in blows.read().filter(|blow| blow.side == Side::Hostile) {
        let is_between_players =
            blow.author != blow.target && is_player(blow.author) && is_player(blow.target);
        for (who, foe) in [(blow.author, None), (blow.target, Some(blow.author))] {
            if let Ok(mut fight) = characters.get_mut(who) {
                fight.foe = foe.or(fight.foe);
                commands.entity(who).insert(InCombat::default());
                if is_between_players {
                    commands.entity(who).insert(PvpFight::default());
                }
            }
        }
    }
}

/// On a client only the clock runs: the server says when a fight ends.
pub(crate) fn follow_fights(time: Res<Time>, mut characters: Query<&mut InCombat>) {
    for mut combat in &mut characters {
        combat.bypass_change_detection().left -= time.delta_secs();
    }
}

type Resting<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static mut Fight,
        &'static mut Health,
        &'static Sheet,
        Option<&'static mut InCombat>,
        Option<&'static mut Riding>,
        Option<&'static mut Wounds>,
    ),
    Without<Dead>,
>;

pub(super) fn recover_health(mut commands: Commands, time: Res<Time>, mut characters: Resting) {
    for (entity, mut fight, mut health, sheet, combat, riding, wounds) in &mut characters {
        if let Some(mut combat) = combat {
            let combat = combat.bypass_change_detection();
            combat.left -= time.delta_secs();
            if combat.left <= 0.0 {
                *fight = Fight::default();
                commands.entity(entity).remove::<InCombat>();
            }
            continue;
        }
        fight.rest += time.delta_secs();
        // Once per second: every change of health is sent to the clients.
        if fight.rest >= 1.0 - 0.0001 {
            fight.rest -= 1.0;
            if health.current < health.max && sheet.0.health_regen > 0.0 {
                let amount = health.max * sheet.0.health_regen;
                health.heal(amount);
            }
            // The animals recover like their player.
            if let Some(mut riding) = riding
                && riding.health.current < riding.health.max
            {
                let amount = riding.health.max * MOUNT_REGEN;
                riding.health.heal(amount);
            }
            if let Some(mut wounds) = wounds {
                wounds.heal(MOUNT_REGEN);
            }
        }
    }
}
