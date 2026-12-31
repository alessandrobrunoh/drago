//! Big battles between players to watch: 20, 50 or 100 on each side, in parties
//! of five, with callers who look for the engage.
//!
//! `cargo run --features dev --example clash -- [20|50|100] [--seed N] [--play]`
//!
//! Without a window: `--pictures <folder>` saves the interesting moments, and
//! `--numbers [battles]` runs the rules alone and prints how they ended.
//! `--frames` draws the first seconds of the battle and prints how long each
//! frame took. `--without-defences` takes the defences of the engages off the fighters, to
//! compare the same seeds with and without them. `--from N` (the same as
//! `--seed`) sets the first seed of `--numbers`, whose last line holds the
//! totals, to add up runs made side by side.

#[path = "clash/marks.rs"]
mod marks;
#[path = "clash/panel.rs"]
mod panel;
#[path = "clash/pictures.rs"]
mod pictures;
#[path = "clash/speed.rs"]
mod speed;
#[path = "clash/watch.rs"]
mod watch;

use std::{path::PathBuf, time::Duration};

use bevy::{
    app::ScheduleRunnerPlugin,
    audio::AudioPlugin,
    prelude::*,
    time::TimeUpdateStrategy,
    window::{ExitCondition, WindowResolution},
    winit::WinitPlugin,
};
use drago_clash::{Clash, battle, field::Field, numbers};
use drago_client::{
    ClientPlugin, RulesPlugin,
    audio::SoundPlugin,
    config::MAP_SEED,
    settings::{Settings, SettingsFile},
    state::AppState,
    world::{generate::generate, grid::Map},
};

struct Options {
    size: usize,
    seed: u64,
    plays: bool,
    pictures: Option<PathBuf>,
    measures_frames: bool,
    numbers: Option<u64>,
    has_defences: bool,
}

impl Options {
    /// The first battle asked for.
    fn clash(&self) -> Clash {
        Clash {
            has_defences: self.has_defences,
            ..Clash::new(self.size, self.seed)
        }
    }
}

fn options() -> Result<Options, String> {
    let mut options = Options {
        size: 20,
        seed: 1,
        plays: false,
        pictures: None,
        measures_frames: false,
        numbers: None,
        has_defences: true,
    };
    let mut arguments = std::env::args().skip(1).peekable();
    while let Some(argument) = arguments.next() {
        match argument.as_str() {
            "20" => options.size = 20,
            "50" => options.size = 50,
            "100" => options.size = 100,
            "--seed" | "--from" => {
                let seed = arguments.next().and_then(|seed| seed.parse().ok());
                options.seed = seed.ok_or("--seed vuole un numero")?;
            }
            "--play" => options.plays = true,
            "--without-defences" => options.has_defences = false,
            "--frames" => options.measures_frames = true,
            "--pictures" => {
                let folder = arguments.next().ok_or("--pictures vuole una cartella")?;
                options.pictures = Some(folder.into());
            }
            "--numbers" => {
                let battles = arguments.peek().and_then(|text| text.parse().ok());
                if battles.is_some() {
                    arguments.next();
                }
                options.numbers = Some(battles.unwrap_or(1));
            }
            other => return Err(format!("argomento sconosciuto: {other}")),
        }
    }
    Ok(options)
}

/// The world of the game without monsters, and the field of the battle on it.
fn battlefield() -> (Map, Field) {
    let mut map = generate(MAP_SEED);
    map.camps.clear();
    map.portals.clear();
    let field = Field::prepare(&mut map);
    (map, field)
}

fn main() -> AppExit {
    let options = match options() {
        Ok(options) => options,
        Err(problem) => {
            eprintln!(
                "{problem}\nuso: clash [20|50|100] [--seed|--from N] [--play] [--without-defences] [--pictures cartella] [--frames] [--numbers [battaglie]]"
            );
            return AppExit::error();
        }
    };
    let (map, field) = battlefield();
    if let Some(battles) = options.numbers {
        numbers::run(map, field, options.clash(), battles);
        return AppExit::Success;
    }
    show(map, field, options)
}

/// The game in a window, or drawing on a picture for the folder asked for.
fn show(map: Map, field: Field, options: Options) -> AppExit {
    let is_headless = options.pictures.is_some() || options.measures_frames;
    let window = Window {
        title: "Drago di Cenere - scontro".to_owned(),
        resolution: if is_headless {
            WindowResolution::new(2560, 1440)
        } else {
            WindowResolution::new(1280, 720)
        },
        ..default()
    };
    // The settings of the player, never written back.
    let mut settings = SettingsFile::find()
        .as_ref()
        .map_or_else(Settings::default, SettingsFile::load);
    // Two hundred fighters would fill the screen with numbers.
    settings.shows_numbers = options.size == 20;
    settings.music = 0;

    let mut app = App::new();
    app.insert_resource(settings)
        .insert_resource(field)
        .insert_resource(watch::Watching::new(options.plays, !is_headless))
        .insert_resource(watch::Restart(options.clash()));
    let plugins = DefaultPlugins
        .set(WindowPlugin {
            primary_window: Some(window),
            exit_condition: if is_headless {
                ExitCondition::DontExit
            } else {
                ExitCondition::OnPrimaryClosed
            },
            ..default()
        })
        .set(ImagePlugin::default_nearest());
    if is_headless {
        app.add_plugins(plugins.disable::<AudioPlugin>().disable::<WinitPlugin>())
            .add_plugins(ScheduleRunnerPlugin::run_loop(Duration::ZERO))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
                1.0 / 30.0,
            )));
    } else {
        app.add_plugins(plugins);
    }
    app.add_plugins((
        RulesPlugin { map, luck: 0 },
        ClientPlugin,
        battle::BattlePlugin,
        watch::WatchPlugin,
        marks::MarksPlugin,
        panel::PanelPlugin,
    ));
    match options.pictures {
        Some(folder) => app.add_plugins(pictures::PicturesPlugin(folder)),
        None if options.measures_frames => app.add_plugins(speed::SpeedPlugin),
        None => app.add_plugins(SoundPlugin),
    };
    app.add_systems(Startup, |mut next: ResMut<NextState<AppState>>| {
        next.set(AppState::Playing);
    })
    .run()
}
