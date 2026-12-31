//! Frames per second and answer time of the server, for who asks for them in
//! the settings.

use std::time::Duration;

use bevy::{
    diagnostic::{DiagnosticsStore, FrameTimeDiagnosticsPlugin},
    prelude::*,
    time::common_conditions::on_timer,
};
use bevy_replicon::prelude::ClientStats;

use super::{INK, TEXT, label, set_text, shown};
use crate::{net::Online, render::atlas::Atlas, settings::Settings, state::AppState};

#[derive(Component)]
struct SpeedText;

pub(super) struct SpeedPlugin;

impl Plugin for SpeedPlugin {
    fn build(&self, app: &mut App) {
        if !app.is_plugin_added::<FrameTimeDiagnosticsPlugin>() {
            app.add_plugins(FrameTimeDiagnosticsPlugin::default());
        }
        app.add_systems(OnEnter(AppState::Playing), spawn)
            .add_systems(
                Update,
                (
                    show.run_if(resource_changed::<Settings>),
                    // Faster than this nobody can read it.
                    write.run_if(on_timer(Duration::from_millis(500))),
                )
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

fn spawn(mut commands: Commands, atlas: Res<Atlas>, settings: Res<Settings>) {
    commands.spawn((
        SpeedText,
        Node {
            position_type: PositionType::Absolute,
            // Above the badges.
            left: px(14),
            top: px(-3),
            border_radius: super::style::INNER,
            ..default()
        },
        BackgroundColor(INK.with_alpha(0.85)),
        label(&atlas, "", 18.0, TEXT),
        shown(settings.shows_speed),
        DespawnOnExit(AppState::Playing),
    ));
}

fn show(settings: Res<Settings>, mut text: Single<&mut Visibility, With<SpeedText>>) {
    text.set_if_neq(shown(settings.shows_speed));
}

fn write(
    settings: Res<Settings>,
    diagnostics: Res<DiagnosticsStore>,
    stats: Res<ClientStats>,
    online: Option<Res<Online>>,
    mut text: Single<&mut Text, With<SpeedText>>,
) {
    if !settings.shows_speed {
        return;
    }
    let frames = diagnostics
        .get(&FrameTimeDiagnosticsPlugin::FPS)
        .and_then(|frames| frames.smoothed());
    let mut parts = vec![frames.map_or("... FPS".to_owned(), |it| format!("{it:.0} FPS"))];
    if online.is_some() {
        parts.push(format!("ping {:.0} ms", stats.rtt * 1000.0));
    }
    set_text(&mut text, parts.join("   "));
}
