//! What happens until somebody wins.

use bevy::prelude::*;

use super::{Battle, Phase, Score, Team, people::go_home};
use crate::{
    actors::{Mover, Player, Position},
    combat::{
        damage::{Dead, Died, Shielded},
        definition::Side,
        fight::{Blow, Fight},
    },
    config::{BASE_RADIUS, DEATH_POINTS, RESULT_TIME},
    world::island::ISLAND,
};

pub(super) fn advance(
    mut commands: Commands,
    time: Res<Time>,
    mut battle: ResMut<Battle>,
    people: Query<(Entity, &Team), With<Player>>,
) {
    match battle.phase {
        Phase::Empty | Phase::Gathering => {}
        Phase::Fighting => {
            battle.clock -= time.delta_secs();
            let mut count = [0; 2];
            for (_, team) in &people {
                count[*team as usize] += 1;
            }
            if let Some(winner) = battle.verdict(count) {
                battle.phase = Phase::Over(winner);
                battle.clock = RESULT_TIME;
            }
        }
        Phase::Over(_) => {
            battle.clock -= time.delta_secs();
            if battle.clock <= 0.0 {
                *battle = Battle {
                    queued: battle.queued,
                    ..default()
                };
                for (player, _) in &people {
                    commands.queue(move |world: &mut World| go_home(world, player));
                }
            }
        }
    }
}

type Guarded<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Team,
        &'static mut Position,
        &'static mut Mover,
        Has<Shielded>,
    ),
    Without<Dead>,
>;

/// A base protects its team, and the opponents cannot enter.
pub(super) fn guard_bases(mut commands: Commands, battle: Res<Battle>, mut players: Guarded) {
    for (entity, team, mut position, mut mover, is_shielded) in &mut players {
        let closed = team.other().base();
        let offset = position.0 - closed;
        if offset.length() < BASE_RADIUS {
            let way = offset
                .try_normalize()
                .unwrap_or_else(|| (ISLAND.center - closed).normalize());
            position.0 = closed + way * (BASE_RADIUS + 0.01);
            mover.stop();
        }
        // Nobody can be hurt once the battle is over.
        let is_safe = matches!(battle.phase, Phase::Over(_))
            || position.0.distance(team.base()) <= BASE_RADIUS;
        if is_safe && !is_shielded {
            commands.entity(entity).insert(Shielded);
        } else if !is_safe && is_shielded {
            commands.entity(entity).remove::<Shielded>();
        }
    }
}

pub(super) fn count_blows(
    battle: Res<Battle>,
    mut blows: MessageReader<Blow>,
    mut scores: Query<&mut Score>,
) {
    if battle.phase != Phase::Fighting {
        blows.clear();
        return;
    }
    for blow in blows.read() {
        if scores.contains(blow.target)
            && let Ok(mut score) = scores.get_mut(blow.author)
        {
            if blow.side == Side::Hostile {
                score.damage += blow.lost;
            }
            score.healing += blow.restored;
        }
    }
}

pub(super) fn count_deaths(
    mut battle: ResMut<Battle>,
    mut deaths: MessageReader<Died>,
    mut players: Query<(&Team, &Fight, &mut Score)>,
) {
    if battle.phase != Phase::Fighting {
        deaths.clear();
        return;
    }
    for death in deaths.read() {
        let Ok((team, fight, mut score)) = players.get_mut(death.0) else {
            continue;
        };
        let (team, foe) = (*team, fight.foe);
        score.deaths += 1;
        battle.lose(team, DEATH_POINTS);
        if let Some(foe) = foe
            && let Ok((other, _, mut score)) = players.get_mut(foe)
            && *other != team
        {
            score.kills += 1;
        }
    }
}
