//! An isometric action game in pixel art.
//!
//! [`RulesPlugin`] holds the whole game without images or windows, so tests can
//! run it on its own. [`ClientPlugin`] adds input, drawing and interface, and
//! [`audio::SoundPlugin`] the sounds.

use bevy::prelude::*;

pub mod actors;
pub mod audio;
pub mod combat;
pub mod config;
pub mod input;
pub mod items;
pub mod render;
pub mod settings;
pub mod state;
pub mod ui;
pub mod world;

use state::AppState;

/// Order of the rules inside each simulation step.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum GameSet {
    /// Active chunks and equipment.
    World,
    /// Player orders and enemy AI.
    Decide,
    Move,
    Combat,
    /// Deaths, returns and new enemies.
    Aftermath,
    Loot,
}

/// Characters created when the game starts.
#[derive(SystemSet, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct SpawnSet;

/// Input, drawing and interface. Needs a window and [`RulesPlugin`].
pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            settings::SettingsPlugin,
            render::RenderPlugin,
            input::InputPlugin,
            ui::InterfacePlugin,
        ));
    }
}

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
                    .run_if(in_state(AppState::Playing)),
            )
            .add_plugins((
                world::WorldPlugin,
                actors::ActorsPlugin,
                combat::CombatPlugin,
                items::ItemsPlugin,
            ));
    }
}
