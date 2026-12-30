//! The two sides of the siege test, and who belongs to them.

use bevy::{platform::collections::HashMap, prelude::*};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum SideId {
    Wolves,
    Ravens,
}

impl SideId {
    pub const ALL: [Self; 2] = [Self::Wolves, Self::Ravens];

    /// Name used in the chat and in the database. It must never change.
    pub const fn key(self) -> &'static str {
        match self {
            Self::Wolves => "lupi",
            Self::Ravens => "corvi",
        }
    }

    pub const fn name(self) -> &'static str {
        match self {
            Self::Wolves => "Lupi di Brina",
            Self::Ravens => "Corvi di Cenere",
        }
    }

    pub fn from_key(key: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|side| side.key() == key)
    }
}

/// A leader builds, declares and claims. A recruit only fights, strikes what
/// stands and passes the gates of the side.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum SideRank {
    Leader,
    Recruit,
}

/// Players of the same side help each other.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Side {
    pub id: SideId,
    pub rank: SideRank,
}

/// Memberships by number of the character. They stay while the person is away,
/// and are put back on whoever enters.
#[derive(Resource, Clone, Debug, Default, PartialEq, Eq)]
pub struct Sides(pub HashMap<u64, Side>);
