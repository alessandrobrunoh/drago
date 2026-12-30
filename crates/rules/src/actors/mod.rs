//! Characters: what player, small enemies and dragon have in common.

use bevy::{ecs::schedule::common_conditions::not, prelude::*};
use bevy_replicon::prelude::Replicated;
use serde::{Deserialize, Serialize};

pub mod ai;
pub mod dragon;
pub mod enemies;
pub mod movement;
pub mod player;
pub mod threat;

pub use drago_content::{ActorKind, definition::Faction};
pub use movement::Mover;
pub use player::Player;

use crate::{
    GameSet,
    battle::Team,
    combat::{
        attack::{Arms, AutoAttack},
        cast::Cooldowns,
        damage::Health,
        definition::Side,
        fight::Fight,
        mana::Mana,
        stats::{Sheet, Stats},
        status::Statuses,
    },
    fame,
    guilds::{GuildId, GuildTag},
    net::Online,
    siege::{Side as SiegeSide, SideId},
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

/// What decides who helps whom. In a query it is [`Allegiance`].
#[derive(Clone, Copy, Debug)]
pub struct Stance {
    entity: Entity,
    faction: Faction,
    party: Option<Party>,
    team: Option<Team>,
    side: Option<SideId>,
    guild: Option<GuildId>,
}

pub type Allegiance = (
    Entity,
    &'static Faction,
    Option<&'static Party>,
    Option<&'static Team>,
    Option<&'static SiegeSide>,
    Option<&'static GuildTag>,
);

/// The values of [`Allegiance`].
type Allegiances<'a> = (
    Entity,
    &'a Faction,
    Option<&'a Party>,
    Option<&'a Team>,
    Option<&'a SiegeSide>,
    Option<&'a GuildTag>,
);

impl From<Allegiances<'_>> for Stance {
    fn from((entity, faction, party, team, side, guild): Allegiances) -> Self {
        Self {
            entity,
            faction: *faction,
            party: party.copied(),
            team: team.copied(),
            side: side.map(|side| side.id),
            guild: guild.map(|guild| guild.id),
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
/// help each other. Players help their team during a battle, their party, their
/// guild and their side of a siege in the open world, and fight everybody else.
/// Between two who took a side in the siege test, the sides decide and not the
/// guild.
pub fn side_of(from: Stance, other: Stance) -> Side {
    let are_companions = if from.team.is_some() || other.team.is_some() {
        from.team == other.team
    } else if from.faction == Faction::Enemies {
        other.faction == Faction::Enemies
    } else {
        let is_siege = from.side.is_some() && other.side.is_some();
        (from.party.is_some() && from.party == other.party)
            || (from.side.is_some() && from.side == other.side)
            || (!is_siege && from.guild.is_some() && from.guild == other.guild)
    };
    if from.entity == other.entity || are_companions {
        Side::Allied
    } else {
        Side::Hostile
    }
}

/// Everything a character needs to walk, cast, strike and be hit.
#[derive(Bundle)]
pub struct Actor {
    kind: ActorKind,
    position: Position,
    facing: Facing,
    body: Body,
    faction: Faction,
    sheet: Sheet,
    health: Health,
    mana: Mana,
    statuses: Statuses,
    cooldowns: Cooldowns,
    arms: Arms,
    attack: AutoAttack,
    fight: Fight,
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
            faction: def.faction,
            sheet: Sheet(def.stats),
            health: Health::full(def.stats.health),
            mana: Mana::full(def.stats.mana),
            statuses: Statuses::immune_to(def.immune_to),
            cooldowns: Cooldowns::default(),
            arms: Arms(def.attack),
            attack: AutoAttack::default(),
            fight: Fight::default(),
            mover: Mover::default(),
            replicated: Replicated,
        }
    }

    /// The same character with the values and the weapon of its equipment.
    fn wearing(mut self, stats: Stats, arms: Arms) -> Self {
        self.sheet = Sheet(stats);
        self.health = Health::full(stats.health);
        self.mana = Mana::full(stats.mana);
        self.arms = arms;
        self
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
                        enemies::forget_riders,
                        enemies::think,
                        dragon::think,
                        threat::show_prey,
                    )
                        .chain()
                        .in_set(GameSet::Decide),
                    (movement::walk, movement::separate)
                        .chain()
                        .in_set(GameSet::Move),
                    (
                        // Before anybody comes back to life.
                        fame::earn,
                        // Who gets up in this step cannot be finished any more,
                        // and who is finished loses everything in it.
                        player::collapse,
                        player::get_up,
                        player::execute,
                        player::respawn,
                        enemies::update_camps,
                        enemies::fade,
                        enemies::remove_dead,
                        dragon::update,
                    )
                        .chain()
                        .in_set(GameSet::Aftermath),
                ),
            );
    }
}
