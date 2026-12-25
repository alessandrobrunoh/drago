//! Characters: what player, small enemies and dragon have in common.

use bevy::{ecs::schedule::common_conditions::not, prelude::*};
use bevy_replicon::prelude::Replicated;
use serde::{Deserialize, Serialize};

pub mod ai;
pub mod dragon;
pub mod enemies;
pub mod movement;
pub mod player;

pub use drago_content::{ActorKind, definition::Faction};
pub use movement::Mover;
pub use player::Player;

use crate::{
    GameSet,
    battle::Team,
    combat::{
        cast::Cooldowns,
        damage::{Health, Power},
        definition::Side,
        status::Statuses,
    },
    net::Online,
    social::Party,
    state::AppState,
};

/// Position on the ground, in tiles.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Position(pub Vec2);

/// Unit vector the character looks towards.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Facing(pub Vec2);

/// Radius of the character on the ground.
#[derive(Component, Clone, Copy, Debug, PartialEq)]
pub struct Body(pub f32);

/// Walking speed without buffs, in tiles per second.
#[derive(Component, Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Speed(pub f32);

/// What decides who helps whom. In a query it is [`Allegiance`].
#[derive(Clone, Copy, Debug)]
pub struct Stance {
    entity: Entity,
    faction: Faction,
    party: Option<Party>,
    team: Option<Team>,
}

pub type Allegiance = (
    Entity,
    &'static Faction,
    Option<&'static Party>,
    Option<&'static Team>,
);

impl From<(Entity, &Faction, Option<&Party>, Option<&Team>)> for Stance {
    fn from(
        (entity, faction, party, team): (Entity, &Faction, Option<&Party>, Option<&Team>),
    ) -> Self {
        Self {
            entity,
            faction: *faction,
            party: party.copied(),
            team: team.copied(),
        }
    }
}

impl Stance {
    pub fn entity(&self) -> Entity {
        self.entity
    }

    pub fn faction(&self) -> Faction {
        self.faction
    }

    pub fn is_in_battle(&self) -> bool {
        self.team.is_some()
    }
}

/// How the second character stands towards the first. Small enemies and dragon
/// help each other. Players help their team during a battle, their party in the
/// open world, and fight everybody else.
pub fn side_of(from: Stance, other: Stance) -> Side {
    let are_companions = if from.team.is_some() || other.team.is_some() {
        from.team == other.team
    } else if from.faction == Faction::Enemies {
        other.faction == Faction::Enemies
    } else {
        from.party.is_some() && from.party == other.party
    };
    if from.entity == other.entity || are_companions {
        Side::Allied
    } else {
        Side::Hostile
    }
}

/// Everything a character needs to walk, cast and be hit.
#[derive(Bundle)]
pub struct Actor {
    kind: ActorKind,
    position: Position,
    facing: Facing,
    body: Body,
    speed: Speed,
    faction: Faction,
    health: Health,
    power: Power,
    statuses: Statuses,
    cooldowns: Cooldowns,
    mover: Mover,
    replicated: Replicated,
}

impl Actor {
    pub fn new(kind: ActorKind, position: Vec2) -> Self {
        let def = kind.def();
        Self {
            kind,
            position: Position(position),
            facing: Facing(Vec2::X),
            body: Body(def.radius),
            speed: Speed(def.speed),
            faction: def.faction,
            health: Health::full(def.health),
            power: Power(def.power),
            statuses: Statuses::default(),
            cooldowns: Cooldowns::default(),
            mover: Mover::default(),
            replicated: Replicated,
        }
    }
}

pub struct ActorsPlugin;

impl Plugin for ActorsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<enemies::CampStates>()
            .init_resource::<dragon::DragonState>()
            .add_systems(
                OnEnter(AppState::Playing),
                (enemies::forget_camps, dragon::spawn_dragon)
                    .run_if(not(resource_exists::<Online>)),
            )
            .add_systems(
                FixedUpdate,
                (
                    (
                        player::handle_commands,
                        player::run_queues,
                        player::follow_orders,
                        enemies::think,
                        dragon::think,
                    )
                        .chain()
                        .in_set(GameSet::Decide),
                    (movement::walk, movement::separate)
                        .chain()
                        .in_set(GameSet::Move),
                    (
                        player::respawn,
                        enemies::update_camps,
                        enemies::remove_dead,
                        dragon::update,
                    )
                        .chain()
                        .in_set(GameSet::Aftermath),
                ),
            );
    }
}
