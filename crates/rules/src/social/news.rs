//! What the server tells each client about the others.

use bevy::{platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::*;

use super::{Companion, Companions, Party, Roster};
use crate::{
    actors::{Player, Position},
    battle::Team,
    combat::damage::Health,
    net::Controller,
};

/// Tells who is playing, when it changes and to those who just entered.
pub(crate) fn tell_roster(
    players: Query<(&Player, &Controller)>,
    newcomers: Query<Entity, Added<AuthorizedClient>>,
    mut last: Local<Roster>,
    mut outbox: MessageWriter<ToClients<Roster>>,
) {
    let mut names: Vec<&String> = players
        .iter()
        .filter(|(_, controller)| controller.0.is_some())
        .map(|(player, _)| &player.name)
        .collect();
    names.sort_unstable();
    if !names.iter().copied().eq(&last.0) {
        last.0 = names.into_iter().cloned().collect();
        outbox.write(ToClients {
            targets: SendTargets::CLIENTS_ONLY,
            message: last.clone(),
        });
        return;
    }
    for client in &newcomers {
        outbox.write(ToClients {
            targets: SendTargets::Single(client.into()),
            message: last.clone(),
        });
    }
}

type Known<'w, 's> = Query<
    'w,
    's,
    (
        &'static Player,
        &'static Controller,
        &'static Position,
        &'static Health,
        Option<&'static Party>,
        Option<&'static Team>,
    ),
    Or<(With<Party>, With<Team>)>,
>;

/// Companions are known wherever they are; opponents never are.
pub(crate) fn tell_companions(players: Known, mut outbox: MessageWriter<ToClients<Companions>>) {
    /// During a battle only the team counts.
    #[derive(PartialEq, Eq, Hash)]
    enum Side {
        Team(Team),
        Party(Party),
    }
    let side = |party: Option<&Party>, team: Option<&Team>| match (team, party) {
        (Some(team), _) => Some(Side::Team(*team)),
        (None, party) => party.map(|party| Side::Party(*party)),
    };
    let mut sides: HashMap<Side, Vec<(Option<ClientId>, Companion)>> = HashMap::default();
    for (player, controller, position, health, party, team) in &players {
        if let Some(side) = side(party, team) {
            let companion = Companion {
                name: player.name.clone(),
                health: health.fraction(),
                position: position.0,
            };
            let people = sides.entry(side).or_default();
            people.push((controller.0, companion));
        }
    }
    for people in sides.values() {
        for (client, me) in people {
            // Someone who lost the connection is still there, but hears nothing.
            let Some(client) = client else { continue };
            let others = people.iter().map(|(_, companion)| companion);
            let others = others.filter(|other| other.name != me.name).cloned();
            outbox.write(ToClients {
                targets: SendTargets::Single(*client),
                message: Companions(others.collect()),
            });
        }
    }
}

/// On a client: keeps the last news.
pub(crate) fn hear_people(
    mut names: MessageReader<Roster>,
    mut near: MessageReader<Companions>,
    mut roster: ResMut<Roster>,
    mut companions: ResMut<Companions>,
) {
    if let Some(news) = names.read().last() {
        *roster = news.clone();
    }
    if let Some(news) = near.read().last() {
        *companions = news.clone();
    }
}
