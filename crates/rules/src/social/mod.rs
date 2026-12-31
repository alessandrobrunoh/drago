//! What people say to each other, and who plays together.
//!
//! Requests arrive a few times per minute, so they are answered one by one with
//! the whole world at hand: two people who join the same party in the same step
//! cannot exceed its size.

mod commands;
mod friends;
mod news;
mod party;
mod talk;

pub use commands::TestCommands;
pub use friends::{FriendEntry, FriendList, FriendState, Friends, Friendship};
pub(crate) use friends::{hear_friends, tell_friends};
pub(crate) use news::{hear_people, tell_companions, tell_roster};
pub(crate) use talk::{find, may_talk, tell};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{GameSet, actors::Player, battle::Team};
use party::{LastParty, dissolve_parties, expire_invitations};
use talk::{Talk, answer_requests};

/// Players with the same number help each other.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Party(pub u32);

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Channel {
    #[default]
    World,
    Party,
    Guild,
}

/// What a person asks, apart from the orders to the character. On a server it
/// can contain anything, so every value is checked.
#[derive(Message, Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SocialCommand {
    Say {
        channel: Channel,
        text: String,
    },
    /// A line that starts with `/`, whole.
    Run {
        text: String,
    },
    Invite {
        name: String,
    },
    Answer {
        accepts: bool,
    },
    LeaveParty,
    JoinBattle,
    LeaveBattle,
    ChooseTeam(Team),
    GetReady {
        is_ready: bool,
    },
    FriendRequest {
        name: String,
    },
    FriendReply {
        other: u64,
        accept: bool,
    },
}

/// Who wrote a line.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Voice {
    World(String),
    Party(String),
    Guild(String),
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

pub(crate) struct SocialPlugin;

impl Plugin for SocialPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LastParty>()
            .init_resource::<Roster>()
            .init_resource::<Friends>()
            .init_resource::<FriendList>()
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
