//! An isometric action game in pixel art.
//!
//! The rules are in the `drago-rules` crate, which the server uses too.
//! [`ClientPlugin`] adds what a person needs to play: input, drawing, interface
//! and the connection to a server.

use bevy::prelude::*;

pub use drago_rules::{
    GameSet, RulesPlugin, SoloPlugin, actors, battle, combat, config, items, net, social, state,
    world,
};

pub mod input;
pub mod online;
pub mod render;
pub mod ui;

/// Input, drawing and interface. Needs a window and [`RulesPlugin`].
pub struct ClientPlugin;

impl Plugin for ClientPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins((
            drago_rules::SoloPlugin,
            online::OnlinePlugin,
            render::RenderPlugin,
            input::InputPlugin,
            ui::InterfacePlugin,
        ));
    }
}
