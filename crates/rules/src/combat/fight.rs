//! Who is fighting, and the health that comes back in peace.

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    damage::{Dead, Health},
    definition::Side,
    stats::Sheet,
};
use crate::config::COMBAT_TIME;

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
}

/// The character gave or took a blow a short time ago: health does not come
/// back, mana is slower, and a player cannot change spells and equipment.
#[derive(Component, Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct InCombat;

/// Clocks of the fights of a character. Clients only know [`InCombat`].
#[derive(Component, Clone, Copy, Debug, Default)]
pub struct Fight {
    /// Seconds since the last blow.
    peace: f32,
    /// Seconds since health came back for the last time.
    rest: f32,
    /// Who hurt the character last, until the fight ends.
    pub foe: Option<Entity>,
}

pub(super) fn remember_blows(
    mut commands: Commands,
    mut blows: MessageReader<Blow>,
    mut characters: Query<(&mut Fight, Has<InCombat>), Without<Dead>>,
) {
    for blow in blows.read().filter(|blow| blow.side == Side::Hostile) {
        for (who, foe) in [(blow.author, None), (blow.target, Some(blow.author))] {
            if let Ok((mut fight, is_fighting)) = characters.get_mut(who) {
                fight.peace = 0.0;
                fight.foe = foe.or(fight.foe);
                if !is_fighting {
                    commands.entity(who).insert(InCombat);
                }
            }
        }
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
        Has<InCombat>,
    ),
    Without<Dead>,
>;

pub(super) fn recover_health(
    mut commands: Commands,
    time: Res<Time>,
    mut characters: Resting,
) {
    for (entity, mut fight, mut health, sheet, is_fighting) in &mut characters {
        if is_fighting {
            fight.peace += time.delta_secs();
            if fight.peace >= COMBAT_TIME {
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
        }
    }
}
