//! Who is fighting, and the health that comes back in peace.

use bevy::{ecs::entity::EntityHashSet, prelude::*};
use serde::{Deserialize, Serialize};

use super::{
    attack::AutoAttack,
    damage::{Dead, Health},
    definition::Side,
    pvp_fight::PvpFight,
    stats::Sheet,
};
use crate::{
    actors::{Faction, Player, dragon::Dragon, enemies::Minion, threat::Threat},
    config::{COMBAT_TIME, MOUNT_REGEN, OPPONENT_MEMORY},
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
#[derive(Component, Clone, Debug, Default)]
pub struct Fight {
    /// Seconds since health came back for the last time.
    rest: f32,
    /// Who hurt the character last, until the fight ends.
    pub foe: Option<Entity>,
    /// Who exchanged hostile blows with the character in this fight.
    opponents: Vec<Opponent>,
}

#[derive(Clone, Copy, Debug)]
struct Opponent {
    who: Entity,
    /// Seconds for which, while alive, it still holds the character after the
    /// last blow between them.
    left: f32,
}

pub(crate) fn remember_blows(
    mut commands: Commands,
    mut blows: MessageReader<Blow>,
    mut characters: Query<&mut Fight, Without<Dead>>,
    factions: Query<&Faction>,
    fallen: Query<(), With<Dead>>,
) {
    let is_player = |who| {
        factions
            .get(who)
            .is_ok_and(|faction| *faction == Faction::Player)
    };
    for blow in blows.read().filter(|blow| blow.side == Side::Hostile) {
        // What a dead enemy, or somebody who is gone, left working on a player
        // starts no fight and renews none.
        let is_left_behind = is_player(blow.target)
            && !factions
                .get(blow.author)
                .is_ok_and(|faction| *faction == Faction::Player || !fallen.contains(blow.author));
        if is_left_behind {
            continue;
        }
        let is_between_players =
            blow.author != blow.target && is_player(blow.author) && is_player(blow.target);
        for (who, other, foe) in [
            (blow.author, blow.target, None),
            (blow.target, blow.author, Some(blow.author)),
        ] {
            if let Ok(mut fight) = characters.get_mut(who) {
                fight.foe = foe.or(fight.foe);
                if other != who {
                    match fight.opponents.iter_mut().find(|known| known.who == other) {
                        Some(known) => known.left = OPPONENT_MEMORY,
                        None => fight.opponents.push(Opponent {
                            who: other,
                            left: OPPONENT_MEMORY,
                        }),
                    }
                }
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
        Has<Player>,
        Has<PvpFight>,
    ),
    Without<Dead>,
>;

type Opponents<'w, 's> = Query<
    'w,
    's,
    (
        &'static Faction,
        Option<&'static AutoAttack>,
        Option<&'static Threat>,
        Has<Minion>,
        Has<Dragon>,
    ),
    Without<Dead>,
>;

/// The players whom some living enemy has in mind: its target, and everybody on
/// its list if it chooses by threat.
fn held_players(enemies: &Opponents) -> EntityHashSet {
    let mut held = EntityHashSet::default();
    for (faction, attack, threat, is_minion, is_dragon) in enemies {
        if *faction != Faction::Enemies {
            continue;
        }
        held.extend(attack.and_then(|attack| attack.target));
        if let Some(threat) = threat.filter(|_| is_minion || is_dragon) {
            held.extend(threat.listed());
        }
    }
    held
}

/// Whether an opponent holds a character without having them in mind: it must be
/// alive, and either have just exchanged a blow with them or choose in its own
/// way, as the bosses of the dungeons, which only let go when they are gone.
fn still_holds(enemies: &Opponents, opponent: &Opponent) -> bool {
    enemies
        .get(opponent.who)
        .is_ok_and(|(faction, _, _, is_minion, is_dragon)| {
            let chooses_alone = *faction == Faction::Enemies && !is_minion && !is_dragon;
            opponent.left > 0.0 || chooses_alone
        })
}

pub(super) fn recover_health(
    mut commands: Commands,
    time: Res<Time>,
    mut characters: Resting,
    enemies: Opponents,
) {
    // Once for everybody, however many they are.
    let held = held_players(&enemies);
    for (entity, mut fight, mut health, sheet, combat, riding, wounds, is_player, is_duelling) in
        &mut characters
    {
        if let Some(mut combat) = combat {
            let combat = combat.bypass_change_detection();
            combat.left -= time.delta_secs();
            for opponent in &mut fight.opponents {
                opponent.left -= time.delta_secs();
            }
            // A player leaves at once when no enemy of this fight is after them.
            // Against other players the whole time always passes.
            let is_left_alone = is_player
                && !is_duelling
                && !fight.opponents.is_empty()
                && !held.contains(&entity)
                && !fight
                    .opponents
                    .iter()
                    .any(|opponent| still_holds(&enemies, opponent));
            if combat.left <= 0.0 || is_left_alone {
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
