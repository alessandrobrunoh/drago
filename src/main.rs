// The copy for the players opens no console window on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::{prelude::*, window::WindowResolution};
use drago::{ClientPlugin, RulesPlugin, config::MAP_SEED, world::generate::generate};

fn main() -> AppExit {
    // The map is always the same, chests and drops are not.
    let luck = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |time| time.as_nanos() as u64);

    let window = Window {
        title: "Drago di Cenere".to_owned(),
        resolution: WindowResolution::new(1280, 720),
        ..default()
    };
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(window),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins((
            RulesPlugin {
                map: generate(MAP_SEED),
                luck,
            },
            ClientPlugin,
        ))
        .run()
}
