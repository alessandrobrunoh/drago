//! What server and clients tell each other about the battle.

use bevy::prelude::*;
use bevy_replicon::prelude::*;

use super::{Battle, Lobby, Phase, Queued, Score, Standing, Standings, Team};
use crate::{actors::Player, net::Controller};

/// Points and towers go to who is fighting, five times per second. The others
/// only need to know who waits and whether the island is free.
pub(crate) fn tell_battle(
    time: Res<Time>,
    battle: Res<Battle>,
    fighters: Query<&Controller, With<Team>>,
    newcomers: Query<Entity, Added<AuthorizedClient>>,
    mut told: Local<Option<(Phase, u16)>>,
    mut since: Local<f32>,
    mut outbox: MessageWriter<ToClients<Battle>>,
) {
    const WAIT: f32 = 0.2;
    let mut tell = |targets| {
        outbox.write(ToClients {
            targets,
            message: battle.clone(),
        });
    };
    *since += time.delta_secs();
    let state = (battle.phase, battle.queued);
    if *told != Some(state) {
        *told = Some(state);
        *since = 0.0;
        tell(SendTargets::CLIENTS_ONLY);
        return;
    }
    for client in &newcomers {
        tell(SendTargets::Single(client.into()));
    }
    if *since >= WAIT {
        *since = 0.0;
        for client in fighters.iter().filter_map(|controller| controller.0) {
            tell(SendTargets::Single(client));
        }
    }
}

/// Who is in the room hears about the others when something changes, and once
/// per second for who has just come back from a lost connection.
pub(crate) fn tell_lobby(
    time: Res<Time>,
    lobby: Res<Lobby>,
    waiting: Query<&Controller, With<Queued>>,
    mut since: Local<f32>,
    mut outbox: MessageWriter<ToClients<Lobby>>,
) {
    *since += time.delta_secs();
    if !lobby.is_changed() && *since < 1.0 {
        return;
    }
    *since = 0.0;
    for client in waiting.iter().filter_map(|controller| controller.0) {
        outbox.write(ToClients {
            targets: SendTargets::Single(client),
            message: lobby.clone(),
        });
    }
}

pub(crate) fn tell_standings(
    scores: Query<(&Player, &Team, &Score, &Controller)>,
    mut outbox: MessageWriter<ToClients<Standings>>,
) {
    if scores.is_empty() {
        return;
    }
    let mut lines: Vec<Standing> = scores
        .iter()
        .map(|(player, team, score, _)| Standing {
            name: player.name.clone(),
            team: *team,
            score: *score,
        })
        .collect();
    lines.sort_by(|a, b| {
        let order = |line: &Standing| (line.score.kills, line.score.towers);
        order(b).cmp(&order(a)).then_with(|| a.name.cmp(&b.name))
    });
    for (.., controller) in &scores {
        if let Some(client) = controller.0 {
            outbox.write(ToClients {
                targets: SendTargets::Single(client),
                message: Standings(lines.clone()),
            });
        }
    }
}

/// On a client: keeps the last news, and lets the clock run.
pub(crate) fn hear_battle(
    time: Res<Time>,
    mut news: MessageReader<Battle>,
    mut lines: MessageReader<Standings>,
    mut seats: MessageReader<Lobby>,
    mut battle: ResMut<Battle>,
    mut standings: ResMut<Standings>,
    mut lobby: ResMut<Lobby>,
) {
    if let Some(news) = news.read().last() {
        *battle = news.clone();
    } else {
        battle.clock = (battle.clock - time.delta_secs()).max(0.0);
    }
    if let Some(news) = lines.read().last() {
        *standings = news.clone();
    }
    if let Some(news) = seats.read().last() {
        lobby.set_if_neq(news.clone());
    }
}
