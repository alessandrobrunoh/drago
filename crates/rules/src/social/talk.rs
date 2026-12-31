//! What people ask and say, and who hears it.

use std::collections::VecDeque;

use bevy::{ecs::message::MessageCursor, platform::collections::HashMap, prelude::*};
use bevy_replicon::prelude::*;

use super::{
    Channel, ChatLine, Party, SocialCommand, Voice,
    commands::run,
    party::{answer, invite, leave_party},
};
use crate::{
    actors::Player,
    battle,
    config::{LONGEST_MESSAGE, MESSAGES, MESSAGES_TIME},
    guilds::{GuildRefusal, Guilds},
    net::Controller,
};

/// Requests read from each person in a single step.
const MOST_REQUESTS: usize = 8;

/// When the last messages and invitations of a player were sent.
#[derive(Component, Debug, Default)]
pub(super) struct Talk(VecDeque<f32>);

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

pub(super) fn answer_requests(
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
            SocialCommand::Run { text } => run(world, player, &text),
            SocialCommand::Invite { name } => {
                if may_talk(world, player) {
                    invite(world, player, &name);
                }
            }
            SocialCommand::Answer { accepts } => answer(world, player, accepts),
            SocialCommand::LeaveParty => leave_party(world, player),
            SocialCommand::JoinBattle => battle::join(world, player),
            SocialCommand::LeaveBattle => battle::leave(world, player),
            SocialCommand::ChooseTeam(team) => battle::choose_team(world, player, team),
            SocialCommand::GetReady { is_ready } => battle::get_ready(world, player, is_ready),
            SocialCommand::FriendRequest { name } => super::friends::request(world, player, name),
            SocialCommand::FriendReply { other, accept } => {
                super::friends::respond(world, player, other, accept)
            }
        }
    }
}

pub(crate) fn find(
    world: &mut World,
    is_right: impl Fn(&Player, &Controller) -> bool,
) -> Option<Entity> {
    world
        .query::<(Entity, &Player, &Controller)>()
        .iter(world)
        .find(|(_, player, controller)| is_right(player, controller))
        .map(|(entity, ..)| entity)
}

pub(super) fn name(world: &World, player: Entity) -> String {
    world
        .get::<Player>(player)
        .map(|player| player.name.clone())
        .unwrap_or_default()
}

pub(super) fn members(world: &mut World, party: Party) -> Vec<Entity> {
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

pub(super) fn tell_party(world: &mut World, party: Party, text: &str) {
    for member in members(world, party) {
        tell(world, member, text);
    }
}

pub(crate) fn may_talk(world: &mut World, player: Entity) -> bool {
    let now = world.resource::<Time>().elapsed_secs();
    let is_allowed = world
        .get_mut::<Talk>(player)
        .is_some_and(|mut talk| talk.allows(now));
    if !is_allowed {
        tell(world, player, "Troppi messaggi: aspetta qualche secondo");
    }
    is_allowed
}

/// Whether the chat of the game could have written it.
pub(super) fn is_readable(text: &str) -> bool {
    text.chars().count() <= LONGEST_MESSAGE && !text.chars().any(char::is_control)
}

fn say(world: &mut World, player: Entity, channel: Channel, text: &str) {
    if !may_talk(world, player) {
        return;
    }
    let text = text.trim();
    if text.is_empty() {
        return;
    }
    if !is_readable(text) {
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
        Channel::Guild => {
            let person = world.get::<Player>(player).map(|player| player.id);
            let guild = person.and_then(|person| world.resource::<Guilds>().of_member(person));
            let Some(guild) = guild else {
                tell(world, player, GuildRefusal::NoGuild.message());
                return;
            };
            let members: Vec<u64> = guild.members.iter().map(|member| member.id).collect();
            let online: Vec<Entity> = world
                .query::<(Entity, &Player)>()
                .iter(world)
                .filter(|(_, player)| members.contains(&player.id))
                .map(|(entity, _)| entity)
                .collect();
            for member in online {
                let line = ChatLine {
                    voice: Voice::Guild(name.clone()),
                    text: text.clone(),
                };
                send(world, member, line);
            }
        }
    }
}
