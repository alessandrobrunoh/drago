//! An isometric action game in pixel art.
//!
//! The rules are in the `drago-rules` crate, which the server uses too.
//! [`ClientPlugin`] adds what a person needs to play: input, drawing, interface
//! and the connection to a server. [`audio::SoundPlugin`] adds the sounds.

use bevy::prelude::*;

pub use drago_rules::{
    GameSet, RulesPlugin, SoloPlugin, actors, battle, combat, config, dungeons, fame, gold, guilds,
    items, market, mounts, net, siege, social, state, world,
};

pub mod audio;
pub mod input;
pub mod keys;
pub mod models;
pub mod online;
pub mod render;
pub mod selection;
pub mod settings;
pub mod ui;

/// Input, drawing and interface. Needs a window and [`RulesPlugin`].
pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            settings::SettingsPlugin,
            keys::KeysPlugin,
            drago_rules::SoloPlugin,
            online::OnlinePlugin,
            render::RenderPlugin,
            input::InputPlugin,
            selection::SelectionPlugin,
            ui::InterfacePlugin,
        ));
    }
}
