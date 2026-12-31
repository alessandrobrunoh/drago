//! How long the frames of a battle take, without a window: from the first blow,
//! when all the spells are in the air. Every run draws the same battle, so two
//! versions of the game can be compared.

use std::time::Instant;

use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        Render, RenderApp, RenderSystems,
        render_resource::{PollType, TextureFormat},
        renderer::RenderDevice,
    },
};
use drago_clash::{Clash, tally::Tally};
use drago_client::state::AppState;

use crate::{
    pictures::{SIZE, wait_for_scene},
    watch::Watching,
};

/// Seconds of the battle that are measured, from the first blow.
const MEASURED: f32 = 20.0;

#[derive(Resource, Default)]
struct Pace {
    last: Option<Instant>,
    /// Milliseconds of each frame.
    frames: Vec<f32>,
}

pub struct SpeedPlugin;

impl Plugin for SpeedPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pace>()
            .add_systems(PostStartup, aim_camera)
            .add_systems(
                Update,
                (wait_for_scene, measure).run_if(in_state(AppState::Playing)),
            );
        // Otherwise the frames pile up on the video card and nobody counts them.
        app.sub_app_mut(RenderApp).add_systems(
            Render,
            (|device: Res<RenderDevice>| {
                device
                    .poll(PollType::wait_indefinitely())
                    .expect("the graphics card answers");
            })
            .after(RenderSystems::Render),
        );
    }
}

fn aim_camera(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera2d>>,
) {
    let canvas = Image::new_target_texture(SIZE.x, SIZE.y, TextureFormat::Rgba8UnormSrgb, None);
    commands.entity(*camera).insert((
        RenderTarget::Image(images.add(canvas).into()),
        IsDefaultUiCamera,
    ));
}

fn measure(
    mut pace: ResMut<Pace>,
    clash: Option<Res<Clash>>,
    tally: Res<Tally>,
    watching: Res<Watching>,
    mut exit: MessageWriter<AppExit>,
) {
    let Some(clash) = clash.filter(|_| !watching.is_paused) else {
        return;
    };
    let Some(contact) = tally.first_contact else {
        return;
    };
    let now = Instant::now();
    if let Some(last) = pace.last.replace(now) {
        pace.frames.push((now - last).as_secs_f32() * 1000.0);
    }
    if clash.clock < contact + MEASURED {
        return;
    }
    pace.frames.sort_by(f32::total_cmp);
    let frames = &pace.frames;
    let average = frames.iter().sum::<f32>() / frames.len() as f32;
    let at = |part: usize| frames[(frames.len() - 1) * part / 100];
    println!(
        "{} frames: average {average:.2} ms, middle {:.2} ms, slowest 5% {:.2} ms, slowest 1% {:.2} ms",
        frames.len(),
        at(50),
        at(95),
        at(99),
    );
    exit.write(AppExit::Success);
}
