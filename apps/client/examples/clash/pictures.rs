//! Saves a picture of the interesting moments of a battle, without a window:
//! to see how it looks while changing it. Time advances in equal steps.

use std::{
    path::PathBuf,
    time::{Duration, Instant},
};

use bevy::{
    camera::RenderTarget,
    prelude::*,
    render::{
        render_resource::TextureFormat,
        view::screenshot::{Screenshot, save_to_disk},
    },
};
use drago_clash::{
    Clash,
    tally::{DEFENCES, Tally},
};
use drago_client::{render::scene::Curtain, state::AppState};

use crate::watch::Watching;

pub const SIZE: UVec2 = UVec2::new(2560, 1440);
/// Engages photographed one after the other, and then one now and then.
const FIRST_ENGAGES: usize = 3;
/// The pictures of the defences, in the order of
/// [`DEFENCES`].
const DEFENCE_NAMES: [&str; DEFENCES.len()] =
    ["aura", "terreno", "falange", "santuario", "ghiaccio"];

#[derive(Resource)]
pub struct Album {
    folder: PathBuf,
    canvas: Handle<Image>,
    /// Pictures still to take: when, and their name.
    due: Vec<(f32, String)>,
    taken: usize,
    seen_engages: usize,
    seen_defences: usize,
    /// Which defences already have their picture.
    has_defence: [bool; DEFENCES.len()],
    had_contact: bool,
    last_engage: f32,
    was_over: bool,
    /// Frames left before leaving, once everything is taken.
    leaving: u32,
}

pub struct PicturesPlugin(pub PathBuf);

impl Plugin for PicturesPlugin {
    fn build(&self, app: &mut App) {
        std::fs::create_dir_all(&self.0).expect("the folder of the pictures can be made");
        app.insert_resource(Album {
            folder: self.0.clone(),
            canvas: Handle::default(),
            due: vec![(3.0, "schieramento".to_owned()), (60.0, "meta".to_owned())],
            taken: 0,
            seen_engages: 0,
            seen_defences: 0,
            has_defence: [false; DEFENCES.len()],
            had_contact: false,
            last_engage: 0.0,
            was_over: false,
            leaving: 90,
        })
        .add_systems(PostStartup, aim_camera)
        .add_systems(Update, wait_for_scene.run_if(in_state(AppState::Playing)))
        .add_systems(Last, shoot.run_if(in_state(AppState::Playing)));
    }
}

/// The camera draws on a picture in memory in place of a window.
fn aim_camera(
    mut commands: Commands,
    mut album: ResMut<Album>,
    mut images: ResMut<Assets<Image>>,
    camera: Single<Entity, With<Camera2d>>,
) {
    let canvas = Image::new_target_texture(SIZE.x, SIZE.y, TextureFormat::Rgba8UnormSrgb, None);
    album.canvas = images.add(canvas);
    commands.entity(*camera).insert((
        RenderTarget::Image(album.canvas.clone().into()),
        IsDefaultUiCamera,
    ));
}

/// Nobody moves until everything can be seen.
pub fn wait_for_scene(
    curtain: Curtain,
    mut watching: ResMut<Watching>,
    mut since: Local<Option<Instant>>,
    mut is_done: Local<bool>,
) {
    /// For the video card to prepare what has just been loaded.
    const REST: Duration = Duration::from_secs(3);
    if *is_done {
        return;
    }
    if !curtain.is_open() {
        *since = None;
        watching.is_paused = true;
    } else if since.get_or_insert_with(Instant::now).elapsed() > REST {
        *is_done = true;
        watching.is_paused = false;
        println!("the scene is ready");
    }
}

fn shoot(
    mut commands: Commands,
    mut album: ResMut<Album>,
    clash: Option<Res<Clash>>,
    tally: Res<Tally>,
    watching: Res<Watching>,
    mut camera: Single<&mut Camera, With<Camera2d>>,
    mut last_shot: Local<f32>,
    mut exit: MessageWriter<AppExit>,
) {
    /// Seconds drawn before and after each picture.
    const AROUND: f32 = 0.12;
    // Stopped until the scene is there, see [`wait_for_scene`].
    let Some(clash) = clash.filter(|_| !watching.is_paused) else {
        return;
    };
    let album = &mut *album;
    let clock = clash.clock;
    if !album.had_contact
        && let Some(at) = tally.first_contact
    {
        album.had_contact = true;
        album.due.push((at + 0.8, "primo-contatto".to_owned()));
    }
    while album.seen_engages < tally.engages.len() {
        let engage = &tally.engages[album.seen_engages];
        album.seen_engages += 1;
        let number = album.seen_engages;
        // The first ones as they open and as they land, then one now and then.
        if number <= FIRST_ENGAGES || engage.started - album.last_engage > 25.0 {
            album.last_engage = engage.started;
            for (after, part) in [(0.5, "apre"), (1.8, "colpisce")] {
                album.due.push((
                    engage.started + after,
                    format!("ingaggio-{number:02}-{part}"),
                ));
            }
        }
    }
    // Each defence the first time somebody uses it.
    for defence in tally.defences.iter().skip(album.seen_defences) {
        album.seen_defences += 1;
        if !album.has_defence[defence.ability] {
            album.has_defence[defence.ability] = true;
            let name = DEFENCE_NAMES[defence.ability].to_owned();
            album.due.push((clock + 0.8, name));
        }
    }
    if !album.was_over && tally.over.is_some() {
        album.was_over = true;
        album.due.retain(|(at, _)| *at <= clock);
        album.due.push((clock + 1.5, "fine".to_owned()));
    }

    // Drawing is what takes time: the rest of the battle goes on unseen.
    let is_drawn =
        clock < *last_shot + AROUND || album.due.iter().any(|(at, _)| *at < clock + AROUND);
    // The one of the scene follows it.
    camera.is_active = is_drawn;

    let ready = album.due.iter().position(|(at, _)| *at <= clock);
    if let Some(ready) = ready {
        *last_shot = clock;
        let (_, name) = album.due.remove(ready);
        album.taken += 1;
        let path = album
            .folder
            .join(format!("{}-{:02}-{name}.png", clash.size, album.taken));
        println!("{clock:6.1} s  {}", path.display());
        commands
            .spawn(Screenshot::image(album.canvas.clone()))
            .observe(save_to_disk(path));
    } else if album.was_over && album.due.is_empty() {
        // The last picture needs some frames to reach the disk.
        album.leaving = album.leaving.saturating_sub(1);
        if album.leaving == 0 {
            exit.write(AppExit::Success);
        }
    }
}
