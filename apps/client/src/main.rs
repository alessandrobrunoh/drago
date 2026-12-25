// The copy for the players opens no console window on Windows.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::time::{SystemTime, UNIX_EPOCH};

use bevy::{prelude::*, window::WindowResolution};
use drago_client::{
    ClientPlugin, RulesPlugin,
    audio::SoundPlugin,
    config::MAP_SEED,
    settings::{Settings, SettingsFile},
    world::generate::generate,
};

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
    let mut app = App::new();
    let file = SettingsFile::find();
    app.insert_resource(
        file.as_ref()
            .map_or_else(Settings::default, SettingsFile::load),
    );
    if let Some(file) = file {
        app.insert_resource(file);
    }
    app.add_plugins(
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
        SoundPlugin,
    ))
    .run()
}
