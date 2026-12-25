//! Capture the points: two teams on an island in the sky, three towers, and the
//! points that each team tries not to lose. One battle at a time.

mod course;
mod matchmaking;
mod news;
mod people;
pub mod teams;
#[cfg(test)]
mod tests;
pub mod towers;

pub(crate) use news::{hear_battle, tell_battle, tell_standings};
pub(crate) use people::{join, leave};

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    GameSet,
    actors::{movement, player},
    config::BATTLE_POINTS,
    world::island::ISLAND,
};
use course::{advance, count_blows, count_deaths, guard_bases};
use matchmaking::gather;
use towers::Tower;

#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Team {
    Blue,
    Red,
}

impl Team {
    pub const ALL: [Self; 2] = [Self::Blue, Self::Red];

    pub fn other(self) -> Self {
        match self {
            Self::Blue => Self::Red,
            Self::Red => Self::Blue,
        }
    }

    pub fn base(self) -> Vec2 {
        ISLAND.bases[self as usize]
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Blue => "Azzurri",
            Self::Red => "Rossi",
        }
    }
}

/// Waits for a battle. Lower numbers came first.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub struct Queued(u32);

/// Where the player was before the battle: the only place worth saving.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct ReturnPoint(pub Vec2);

/// What a player did in the battle.
#[derive(Component, Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Score {
    pub kills: u16,
    pub deaths: u16,
    pub damage: f32,
    pub healing: f32,
    pub towers: u16,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Phase {
    /// Not enough people.
    #[default]
    Empty,
    Gathering,
    Fighting,
    /// With the winner, if there is one.
    Over(Option<Team>),
}

/// The only battle. Clients receive a copy.
#[derive(Resource, Message, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Battle {
    pub phase: Phase,
    /// Seconds left in this phase.
    pub clock: f32,
    /// Blue first, like everything that has one value for each team.
    pub points: [u16; 2],
    pub towers: [Tower; 3],
    pub queued: u16,
    #[serde(skip)]
    since_damage: f32,
}

impl Default for Battle {
    fn default() -> Self {
        Self {
            phase: Phase::Empty,
            clock: 0.0,
            points: [BATTLE_POINTS; 2],
            towers: [Tower::default(); 3],
            queued: 0,
            since_damage: 0.0,
        }
    }
}

impl Battle {
    fn lose(&mut self, team: Team, points: u16) {
        let left = &mut self.points[team as usize];
        *left = left.saturating_sub(points);
    }

    /// How the battle ends with these people still in it, or `None` if it goes on.
    fn verdict(&self, people: [usize; 2]) -> Option<Option<Team>> {
        let [blue, red] = self.points;
        let winner = |blue: usize, red: usize| match blue.cmp(&red) {
            std::cmp::Ordering::Greater => Some(Team::Blue),
            std::cmp::Ordering::Less => Some(Team::Red),
            std::cmp::Ordering::Equal => None,
        };
        if people.contains(&0) {
            // Whoever stayed wins, whatever the points.
            Some(winner(people[0], people[1]))
        } else if self.points.contains(&0) || self.clock <= 0.0 {
            Some(winner(blue.into(), red.into()))
        } else {
            None
        }
    }
}

/// One line of the table of a battle.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Standing {
    pub name: String,
    pub team: Team,
    pub score: Score,
}

#[derive(Message, Resource, Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Standings(pub Vec<Standing>);

#[derive(Resource, Default)]
struct LastTicket(u32);

pub(crate) struct BattlePlugin;

impl Plugin for BattlePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Battle>()
            .init_resource::<Standings>()
            .init_resource::<LastTicket>()
            .add_systems(
                FixedUpdate,
                (
                    guard_bases.in_set(GameSet::Move).after(movement::separate),
                    (
                        count_blows,
                        count_deaths,
                        towers::hold_towers,
                        gather,
                        advance,
                    )
                        .chain()
                        .in_set(GameSet::Aftermath)
                        .before(player::respawn),
                ),
            );
    }
}
