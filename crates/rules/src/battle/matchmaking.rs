//! Makes two teams with who is waiting.

use bevy::{platform::collections::HashMap, prelude::*};

use super::{
    Battle, Phase, Queued, Team,
    people::{enter, spot},
    teams,
};
use crate::{
    combat::{damage::Dead, fight::InCombat},
    config::{BATTLE_TIME, GATHERING_TIME},
    net::Controller,
    social::Party,
};

type Waiting<'w, 's> = Query<
    'w,
    's,
    (
        Entity,
        &'static Queued,
        &'static Controller,
        Option<&'static Party>,
        Has<InCombat>,
        Has<Dead>,
    ),
>;

pub(super) fn gather(
    mut commands: Commands,
    time: Res<Time>,
    mut battle: ResMut<Battle>,
    waiting: Waiting,
) {
    let queued = waiting.iter().len() as u16;
    if battle.queued != queued {
        battle.queued = queued;
    }
    let mut ready = Vec::new();
    for (entity, ticket, controller, party, is_fighting, is_dead) in &waiting {
        if controller.0.is_none() {
            // The connection was lost.
            commands.entity(entity).remove::<Queued>();
        } else if !is_fighting && !is_dead {
            ready.push((*ticket, entity, party.copied()));
        }
    }
    if !matches!(battle.phase, Phase::Empty | Phase::Gathering) {
        return;
    }
    ready.sort_unstable_by_key(|(ticket, ..)| *ticket);
    let teams = form_teams(&ready);
    match (battle.phase, teams) {
        (Phase::Empty, Some(_)) => {
            battle.phase = Phase::Gathering;
            battle.clock = GATHERING_TIME;
        }
        (Phase::Gathering, None) => battle.phase = Phase::Empty,
        (Phase::Gathering, Some(teams)) => {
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
            for (team, players) in Team::ALL.into_iter().zip(teams) {
                for (index, player) in players.into_iter().enumerate() {
                    commands.queue(move |world: &mut World| {
                        enter(world, player, team, spot(team, index));
                    });
                }
            }
        }
        _ => {}
    }
}

/// People of the same party stay together.
fn form_teams(ready: &[(Queued, Entity, Option<Party>)]) -> Option<[Vec<Entity>; 2]> {
    let mut groups: Vec<Vec<Entity>> = Vec::new();
    let mut parties: HashMap<Party, usize> = HashMap::default();
    for &(_, player, party) in ready {
        let known = party.and_then(|party| parties.get(&party).copied());
        if let Some(group) = known {
            groups[group].push(player);
        } else {
            if let Some(party) = party {
                parties.insert(party, groups.len());
            }
            groups.push(vec![player]);
        }
    }
    let sizes: Vec<usize> = groups.iter().map(Vec::len).collect();
    let choice = teams::split(&sizes)?;
    let mut teams = [Vec::new(), Vec::new()];
    for (group, team) in groups.into_iter().zip(choice) {
        if let Some(team) = team {
            teams[team as usize].extend(group);
        }
    }
    Some(teams)
}
