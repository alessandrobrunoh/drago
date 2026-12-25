//! What people say to each other, and who plays together.
//!
//! Requests arrive a few times per minute, so they are answered one by one with
//! the whole world at hand: two people who join the same party in the same step
//! cannot exceed its size.

use std::collections::VecDeque;

use bevy::{
    ecs::message::MessageCursor,
    platform::collections::{HashMap, HashSet},
    prelude::*,
};
use bevy_replicon::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    GameSet,
    actors::{Player, Position},
    battle::{self, Team},
    combat::damage::Health,
    config::{INVITATION_TIME, LONGEST_MESSAGE, MESSAGES, MESSAGES_TIME, PARTY_SIZE},
    net::Controller,
};

/// Requests read from each person in a single step.
const MOST_REQUESTS: usize = 8;

/// Players with the same number help each other.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Party(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Channel {
    #[default]
    World,
    Party,
}

/// What a person asks, apart from the orders to the character. On a server it
/// can contain anything, so every value is checked.
#[derive(Message, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocialCommand {
    Say { channel: Channel, text: String },
    Invite { name: String },
    Answer { accepts: bool },
    LeaveParty,
    JoinBattle,
    LeaveBattle,
}

/// Who wrote a line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Voice {
    World(String),
    Party(String),
    /// The game itself, for one person only.
    Game,
}

#[derive(Message, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ChatLine {
    pub voice: Voice,
    pub text: String,
}

/// Somebody wants us in their party.
#[derive(Message, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Invitation {
    pub from: String,
}

/// Names of the people playing, in alphabetical order.
#[derive(Message, Resource, Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Roster(pub Vec<String>);

/// Someone on our side, however far.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Companion {
    pub name: String,
    /// Share of health left, zero for the dead.
    pub health: f32,
    pub position: Vec2,
}

/// The rest of the team during a battle, of the party otherwise.
#[derive(Message, Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Companions(pub Vec<Companion>);

/// An invitation without an answer yet.
#[derive(Component, Debug)]
struct Invited {
    by: Entity,
    left: f32,
}

/// When the last messages and invitations of a player were sent.
#[derive(Component, Debug, Default)]
struct Talk(VecDeque<f32>);

impl Talk {
    /// Whether one more is allowed now; if so it is counted.
    fn allows(&mut self, now: f32) -> bool {
        while self.0.front().is_some_and(|at| now - at >= MESSAGES_TIME) {
            self.0.pop_front();
        }
        let is_allowed = self.0.len() < MESSAGES;
        if is_allowed {
            self.0.push_back(now);
        }
        is_allowed
    }
}

#[derive(Resource, Default)]
struct LastParty(u32);

pub(crate) struct SocialPlugin;

impl Plugin for SocialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LastParty>()
            .init_resource::<Roster>()
            .init_resource::<Companions>()
            .register_required_components::<Player, Talk>()
            .add_systems(
                FixedUpdate,
                (expire_invitations, answer_requests, dissolve_parties)
                    .chain()
                    .in_set(GameSet::World),
            );
    }
}

fn answer_requests(
    world: &mut World,
    mut cursor: Local<MessageCursor<FromClient<SocialCommand>>>,
    mut counts: Local<HashMap<ClientId, usize>>,
) {
    let inbox = world.resource::<Messages<FromClient<SocialCommand>>>();
    if cursor.is_empty(inbox) {
        return;
    }
    counts.clear();
    let requests: Vec<_> = cursor
        .read(inbox)
        .filter(|request| {
            let count = counts.entry(request.client_id).or_default();
            *count += 1;
            *count <= MOST_REQUESTS
        })
        .cloned()
        .collect();
    for FromClient { client_id, message } in requests {
        let Some(player) = find(world, |_, controller| controller.0 == Some(client_id)) else {
            continue;
        };
        match message {
            SocialCommand::Say { channel, text } => say(world, player, channel, &text),
            SocialCommand::Invite { name } => invite(world, player, &name),
            SocialCommand::Answer { accepts } => answer(world, player, accepts),
            SocialCommand::LeaveParty => leave_party(world, player),
            SocialCommand::JoinBattle => battle::join(world, player),
            SocialCommand::LeaveBattle => battle::leave(world, player),
        }
    }
}

fn find(world: &mut World, is_right: impl Fn(&Player, &Controller) -> bool) -> Option<Entity> {
    world
        .query::<(Entity, &Player, &Controller)>()
        .iter(world)
        .find(|(_, player, controller)| is_right(player, controller))
        .map(|(entity, ..)| entity)
}

fn name(world: &World, player: Entity) -> String {
    world
        .get::<Player>(player)
        .map(|player| player.name.clone())
        .unwrap_or_default()
}

fn members(world: &mut World, party: Party) -> Vec<Entity> {
    world
        .query::<(Entity, &Party)>()
        .iter(world)
        .filter(|(_, other)| **other == party)
        .map(|(entity, _)| entity)
        .collect()
}

fn send(world: &mut World, to: Entity, line: ChatLine) {
    if let Some(client) = world.get::<Controller>(to).and_then(|it| it.0) {
        world.write_message(ToClients {
            targets: SendTargets::Single(client),
            message: line,
        });
    }
}

/// A line of the game for one person.
pub(crate) fn tell(world: &mut World, to: Entity, text: impl Into<String>) {
    let line = ChatLine {
        voice: Voice::Game,
        text: text.into(),
    };
    send(world, to, line);
}

fn tell_party(world: &mut World, party: Party, text: &str) {
    for member in members(world, party) {
        tell(world, member, text);
    }
}

fn may_talk(world: &mut World, player: Entity) -> bool {
    let now = world.resource::<Time>().elapsed_secs();
    let is_allowed = world
        .get_mut::<Talk>(player)
        .is_some_and(|mut talk| talk.allows(now));
    if !is_allowed {
        tell(world, player, "Troppi messaggi: aspetta qualche secondo");
    }
    is_allowed
}

fn say(world: &mut World, player: Entity, channel: Channel, text: &str) {
    if !may_talk(world, player) {
        return;
    }
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    if text.chars().count() > LONGEST_MESSAGE || text.chars().any(char::is_control) {
        tell(world, player, "Messaggio non valido");
        return;
    }
    let name = name(world, player);
    let text = text.to_owned();
    match channel {
        Channel::World => {
            world.write_message(ToClients {
                targets: SendTargets::All,
                message: ChatLine {
                    voice: Voice::World(name),
                    text,
                },
            });
        }
        Channel::Party => {
            let Some(party) = world.get::<Party>(player).copied() else {
                tell(world, player, "Non sei in un gruppo");
                return;
            };
            for member in members(world, party) {
                let line = ChatLine {
                    voice: Voice::Party(name.clone()),
                    text: text.clone(),
                };
                send(world, member, line);
            }
        }
    }
}

fn invite(world: &mut World, player: Entity, wanted: &str) {
    if !may_talk(world, player) {
        return;
    }
    // Names are unique without looking at capital letters.
    let lower = wanted.trim().to_lowercase();
    let guest = find(world, |other, controller| {
        controller.0.is_some() && other.name.to_lowercase() == lower
    });
    let Some(guest) = guest else {
        tell(world, player, "Nessuno con questo nome sta giocando");
        return;
    };
    let guest_name = name(world, guest);
    let own = world.get::<Party>(player).copied();
    let problem = if guest == player {
        "Non puoi invitare te stesso".to_owned()
    } else if world.get::<Party>(guest).is_some() {
        format!("{guest_name} è già in un gruppo")
    } else if own.is_some_and(|party| members(world, party).len() >= PARTY_SIZE) {
        "Il gruppo è al completo".to_owned()
    } else if world.get::<Invited>(guest).is_some() {
        format!("{guest_name} ha già un invito")
    } else {
        let from = name(world, player);
        world.entity_mut(guest).insert(Invited {
            by: player,
            left: INVITATION_TIME,
        });
        if let Some(client) = world.get::<Controller>(guest).and_then(|it| it.0) {
            world.write_message(ToClients {
                targets: SendTargets::Single(client),
                message: Invitation { from },
            });
        }
        format!("Hai invitato {guest_name}")
    };
    tell(world, player, problem);
}

fn answer(world: &mut World, player: Entity, accepts: bool) {
    let Some(invited) = world.entity_mut(player).take::<Invited>() else {
        tell(world, player, "L'invito è scaduto");
        return;
    };
    let host = invited.by;
    let own_name = name(world, player);
    if !accepts {
        tell(world, host, format!("{own_name} ha rifiutato l'invito"));
        return;
    }
    let is_here = world
        .get::<Controller>(host)
        .is_some_and(|controller| controller.0.is_some());
    if !is_here {
        tell(world, player, "Chi ti ha invitato non è più qui");
        return;
    }
    // Both may have entered other parties in the meantime.
    if world.get::<Party>(player).is_some() {
        tell(world, player, "Sei già in un gruppo");
        return;
    }
    let party = match world.get::<Party>(host).copied() {
        Some(party) if members(world, party).len() >= PARTY_SIZE => {
            tell(world, player, "Il gruppo è al completo");
            return;
        }
        Some(party) => party,
        None => {
            let mut last = world.resource_mut::<LastParty>();
            last.0 = last.0.wrapping_add(1);
            let party = Party(last.0);
            world.entity_mut(host).insert(party);
            party
        }
    };
    world.entity_mut(player).insert(party);
    tell_party(world, party, &format!("{own_name} entra nel gruppo"));
}

fn leave_party(world: &mut World, player: Entity) {
    let Some(party) = world.entity_mut(player).take::<Party>() else {
        tell(world, player, "Non sei in un gruppo");
        return;
    };
    let text = format!("{} lascia il gruppo", name(world, player));
    tell(world, player, "Hai lasciato il gruppo");
    tell_party(world, party, &text);
}

fn expire_invitations(
    mut commands: Commands,
    time: Res<Time>,
    mut invited: Query<(Entity, &mut Invited)>,
) {
    for (entity, mut invited) in &mut invited {
        invited.left -= time.delta_secs();
        if invited.left <= 0.0 {
            commands.entity(entity).remove::<Invited>();
        }
    }
}

/// Nobody is a party alone, also when the others left the world.
fn dissolve_parties(
    mut commands: Commands,
    members: Query<(Entity, &Party, &Controller)>,
    mut lines: MessageWriter<ToClients<ChatLine>>,
) {
    let (mut seen, mut shared) = (HashSet::new(), HashSet::new());
    for (_, party, _) in &members {
        if !seen.insert(*party) {
            shared.insert(*party);
        }
    }
    for (entity, party, controller) in &members {
        if shared.contains(party) {
            continue;
        }
        commands.entity(entity).remove::<Party>();
        if let Some(client) = controller.0 {
            lines.write(ToClients {
                targets: SendTargets::Single(client),
                message: ChatLine {
                    voice: Voice::Game,
                    text: "Il gruppo si è sciolto".to_owned(),
                },
            });
        }
    }
}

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
