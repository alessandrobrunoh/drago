//! The rules of the game, without images or windows.
//!
//! The server runs them for everybody. A single player runs them on their own
//! computer. Who plays on a server only follows what the server says: see
//! [`net`].

use bevy::{ecs::schedule::common_conditions::not, prelude::*};

pub mod actors;
pub mod battle;
pub mod combat;
pub mod config;
pub mod dungeons;
pub mod fame;
pub mod gathering;
pub mod gold;
pub mod guilds;
pub mod items;
pub mod market;
pub mod mail;
pub mod mounts;
pub mod net;
pub mod siege;
pub mod social;
pub mod state;
pub mod world;

use net::Online;
use state::AppState;

/// Order of the rules inside each simulation step.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameSet {
    /// Active chunks, equipment, and what people ask each other.
    World,
    /// Player orders and enemy AI.
    Decide,
    Move,
    Combat,
    /// Deaths, returns and new enemies.
    Aftermath,
    Loot,
}

/// Runs the rules, on the server and in single player. A client that is online
/// uses the same plugin, but its rules stay still.
pub struct RulesPlugin {
    pub map: world::grid::Map,
    /// Seed of chests and drops, separate from the map.
    pub luck: u64,
}

impl Plugin for RulesPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.map.clone())
            .insert_resource(world::random::Rng::new(self.luck))
            .insert_resource(Time::<Fixed>::from_hz(config::TICKS_PER_SECOND))
            .init_state::<AppState>()
            .configure_sets(
                FixedUpdate,
                (
                    GameSet::World,
                    GameSet::Decide,
                    GameSet::Move,
                    GameSet::Combat,
                    GameSet::Aftermath,
                    GameSet::Loot,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing))
                    .run_if(not(resource_exists::<Online>)),
            )
            .add_plugins((
                net::NetPlugin,
                world::WorldPlugin,
                actors::ActorsPlugin,
                combat::CombatPlugin,
                items::ItemsPlugin,
                market::MarketPlugin,
                gathering::GatheringPlugin,
                mounts::MountsPlugin,
                social::SocialPlugin,
                battle::BattlePlugin,
                dungeons::DungeonsPlugin,
                siege::SiegePlugin,
                guilds::GuildsPlugin,
            ));
    }
}

/// Creates the only player when the game starts without a server.
pub struct SoloPlugin;

impl Plugin for SoloPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            OnEnter(AppState::Playing),
            actors::player::spawn_solo.run_if(not(resource_exists::<Online>)),
        );
    }
}
