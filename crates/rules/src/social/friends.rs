//! A single directed request becomes a mutual friendship when accepted.

use std::collections::{BTreeMap, BTreeSet};

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};

use super::{find, may_talk, tell};
use crate::{actors::Player, net::Controller};

#[derive(Clone, Debug)]
pub struct Friendship {
    pub from: u64,
    pub to: u64,
    pub from_name: String,
    pub to_name: String,
    pub accepted: bool,
}

type Pair = (u64, u64);

fn pair(a: u64, b: u64) -> Pair {
    (a.min(b), a.max(b))
}

#[derive(Resource, Default)]
pub struct Friends {
    links: BTreeMap<Pair, Friendship>,
    changed: BTreeSet<Pair>,
}

impl Friends {
    pub fn restored(links: impl IntoIterator<Item = Friendship>) -> Self {
        Self {
            links: links
                .into_iter()
                .map(|link| (pair(link.from, link.to), link))
                .collect(),
            changed: BTreeSet::new(),
        }
    }

    pub fn take_changes(&mut self) -> Vec<(Pair, Option<Friendship>)> {
        std::mem::take(&mut self.changed)
            .into_iter()
            .map(|pair| (pair, self.links.get(&pair).cloned()))
            .collect()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum FriendState {
    Incoming,
    Outgoing,
    Accepted,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendEntry {
    pub id: u64,
    pub name: String,
    pub state: FriendState,
    pub online: bool,
}

#[derive(Resource, Message, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendList(pub Vec<FriendEntry>);

pub(super) fn request(world: &mut World, player: Entity, name: String) {
    if name.len() > 96 || !may_talk(world, player) {
        return;
    }
    let Some(other) = find(world, |who, controller| {
        controller.0.is_some() && who.name.to_lowercase() == name.trim().to_lowercase()
    }) else {
        tell(world, player, "Questo personaggio non è in linea");
        return;
    };
    let (Some(from), Some(to)) = (world.get::<Player>(player), world.get::<Player>(other)) else {
        return;
    };
    if from.id == to.id {
        return;
    }
    let key = pair(from.id, to.id);
    let link = Friendship {
        from: from.id,
        to: to.id,
        from_name: from.name.clone(),
        to_name: to.name.clone(),
        accepted: false,
    };
    let mut friends = world.resource_mut::<Friends>();
    let count = |id| {
        friends
            .links
            .keys()
            .filter(|(a, b)| *a == id || *b == id)
            .count()
    };
    if friends.links.contains_key(&key) || count(link.from) >= 100 || count(link.to) >= 100 {
        return;
    }
    friends.links.insert(key, link);
    friends.changed.insert(key);
    tell(world, other, "Hai ricevuto una richiesta di amicizia (O)");
}

pub(super) fn respond(world: &mut World, player: Entity, other: u64, accept: bool) {
    let Some(me) = world.get::<Player>(player).map(|who| who.id) else {
        return;
    };
    let key = pair(me, other);
    let mut friends = world.resource_mut::<Friends>();
    let Some(link) = friends.links.get_mut(&key) else {
        return;
    };
    if accept {
        if link.to != me || link.accepted {
            return;
        }
        link.accepted = true;
    } else {
        friends.links.remove(&key);
    }
    friends.changed.insert(key);
}

pub(crate) fn tell_friends(
    players: Query<(&Player, &Controller)>,
    friends: Res<Friends>,
    mut last: Local<BTreeMap<u64, (ClientId, FriendList)>>,
    mut last_online: Local<BTreeMap<u64, ClientId>>,
    mut out: MessageWriter<ToClients<FriendList>>,
) {
    let online: BTreeMap<_, _> = players
        .iter()
        .filter_map(|(p, c)| Some((p.id, c.0?)))
        .collect();
    if !friends.is_changed() && *last_online == online {
        return;
    }
    last.retain(|id, _| online.contains_key(id));
    for (&id, &client) in &online {
        let list = FriendList(
            friends
                .links
                .values()
                .filter_map(|link| {
                    let (other, name, pending) = if link.from == id {
                        (link.to, &link.to_name, FriendState::Outgoing)
                    } else if link.to == id {
                        (link.from, &link.from_name, FriendState::Incoming)
                    } else {
                        return None;
                    };
                    Some(FriendEntry {
                        id: other,
                        name: name.clone(),
                        state: if link.accepted {
                            FriendState::Accepted
                        } else {
                            pending
                        },
                        online: online.contains_key(&other),
                    })
                })
                .collect(),
        );
        if last
            .get(&id)
            .is_some_and(|(previous, old)| *previous == client && *old == list)
        {
            continue;
        }
        last.insert(id, (client, list.clone()));
        out.write(ToClients {
            targets: SendTargets::Single(client),
            message: list,
        });
    }
    *last_online = online;
}

pub(crate) fn hear_friends(mut inbox: MessageReader<FriendList>, mut list: ResMut<FriendList>) {
    if let Some(news) = inbox.read().last() {
        *list = news.clone();
    }
}
