//! The room where people wait for a battle. Everybody chooses a team and says
//! when they are ready: the battle starts a little after the last one.

use bevy::prelude::*;

use super::{
    Battle, Lobby, Phase, Queued, Seat, Team,
    people::{enter, leave, spot},
};
use crate::{
    actors::Player,
    combat::damage::Dead,
    config::{BATTLE_TIME, COUNTDOWN_TIME},
    net::Controller,
};

type Waiting<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Player,
        &'static Queued,
        &'static Controller,
        Has<Dead>,
    ),
>;

pub(super) fn gather(
    mut commands: Commands,
    time: Res<Time>,
    mut battle: ResMut<Battle>,
    mut lobby: ResMut<Lobby>,
    waiting: Waiting,
) {
    let mut people = Vec::new();
    for (entity, player, queued, controller, is_dead) in &waiting {
        if controller.0.is_none() || is_dead {
            // Nobody has to wait for who lost the connection.
            commands.queue(move |world: &mut World| leave(world, entity));
        } else {
            people.push((*queued, entity, player));
        }
    }
    people.sort_unstable_by_key(|(queued, ..)| queued.ticket);
    let seats = people.iter().map(|(queued, _, player)| Seat {
        name: player.name.clone(),
        team: queued.team,
        is_ready: queued.is_ready,
    });
    lobby.set_if_neq(Lobby(seats.collect()));
    let queued = people.len() as u16;
    if battle.queued != queued {
        battle.queued = queued;
    }

    match (battle.phase, lobby.is_ready()) {
        (Phase::Empty, true) => {
            battle.phase = Phase::Starting;
            battle.clock = COUNTDOWN_TIME;
        }
        // Somebody arrived, left or changed their mind.
        (Phase::Starting, false) => battle.phase = Phase::Empty,
        (Phase::Starting, true) => {
            battle.clock -= time.delta_secs();
            if battle.clock > 0.0 {
                return;
            }
            *battle = Battle {
                phase: Phase::Fighting,
                clock: BATTLE_TIME,
                queued,
                ..default()
            };
            for team in Team::ALL {
                let mates = people.iter().filter(|(queued, ..)| queued.team == team);
                for (index, &(_, player, _)) in mates.enumerate() {
                    commands.queue(move |world: &mut World| {
                        enter(world, player, team, spot(team, index));
                    });
                }
            }
        }
        _ => {}
    }
}
