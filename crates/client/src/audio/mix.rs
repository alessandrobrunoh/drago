//! Plays the sounds, with few voices, and blends music and wind.

use bevy::{audio::Volume, ecs::system::SystemParam, prelude::*, window::PrimaryWindow};

use super::{Loop, Sound, Speaker, Voice};
use crate::{
    actors::{Position, dragon::Dragon},
    combat::damage::{Dead, Shielded},
    online::LocalPlayer,
    settings::{LEVELS, Settings},
    state::AppState,
    world::grid::{Map, Zone},
};

/// Shortest time, in seconds, before the same sound can start again: together they would only be louder.
pub(super) const REST: f32 = 0.045;

/// Sounds playing at the same time, loops excluded.
const VOICES: usize = 24;

/// Seconds to go from a piece of music to another.
const FADE: f32 = 1.8;

pub(super) fn play_cues(
    mut commands: Commands,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    silence: Silence,
    mut speaker: ResMut<Speaker>,
    voices: Query<(), With<Voice>>,
) {
    let seconds = time.delta_secs();
    let level = silence.gain(settings.effects);
    let mut free = VOICES.saturating_sub(voices.iter().len());
    let speaker = &mut *speaker;
    for silence in &mut speaker.silence {
        *silence += seconds;
    }
    let (files, silence) = (&speaker.files, &mut speaker.silence);
    speaker.cues.retain_mut(|cue| {
        cue.delay -= seconds;
        if cue.delay > 0.0 {
            return true;
        }
        let index = cue.sound as usize;
        let volume = cue.volume * level;
        if volume > 0.01 && silence[index] >= REST && free > 0 {
            silence[index] = 0.0;
            free -= 1;
            commands.spawn((
                Voice,
                AudioPlayer(files[index].clone()),
                PlaybackSettings::DESPAWN
                    .with_volume(Volume::Linear(volume))
                    .with_speed(cue.speed),
            ));
        }
        false
    });
}

/// Whether the person looks at another window and wants silence meanwhile.
#[derive(SystemParam)]
pub(super) struct Silence<'w, 's> {
    settings: Res<'w, Settings>,
    window: Query<'w, 's, &'static Window, With<PrimaryWindow>>,
}

impl Silence<'_, '_> {
    fn is_wanted(&self) -> bool {
        self.settings.mutes_in_background && self.window.iter().any(|window| !window.focused)
    }

    /// How loud something with this level is now.
    fn gain(&self, level: u8) -> f32 {
        if self.is_wanted() { 0.0 } else { gain(level) }
    }
}

/// Ears are not linear: half the level must sound half as loud.
fn gain(level: u8) -> f32 {
    (f32::from(level) / f32::from(LEVELS)).powi(2)
}

pub(super) fn mix_loops(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    silence: Silence,
    state: Res<State<AppState>>,
    map: Res<Map>,
    player: Query<&Position, With<LocalPlayer>>,
    fight: Query<(), (With<Dragon>, Without<Shielded>, Without<Dead>)>,
    mut loops: Query<(&mut Loop, &mut AudioSink)>,
) {
    let zone = player
        .iter()
        .next()
        .filter(|_| *state.get() == AppState::Playing)
        .and_then(|at| map.tile_at(at.0))
        .map(|tile| tile.zone());
    let wind = zone.map(|zone| match zone {
        Zone::Meadow => Sound::WindMeadow,
        Zone::Forest => Sound::WindForest,
        Zone::Rocks => Sound::WindRocks,
        Zone::Ash => Sound::WindAsh,
    });
    let music = if zone.is_some() && !fight.is_empty() {
        Sound::MusicBoss
    } else {
        Sound::MusicExplore
    };
    let step = time.delta_secs() / FADE;
    for (mut track, mut sink) in &mut loops {
        let is_music = matches!(track.sound, Sound::MusicExplore | Sound::MusicBoss);
        let target = if track.sound == music {
            silence.gain(settings.music)
        } else if Some(track.sound) == wind {
            0.5 * silence.gain(settings.effects)
        } else {
            0.0
        };
        let change = (target - track.volume).clamp(-step, step);
        if change != 0.0 {
            track.volume += change;
            sink.set_volume(Volume::Linear(track.volume));
        }
        // A silent loop costs nothing, and the fight always starts from its first note.
        if track.volume <= 0.0 && target <= 0.0 {
            if !sink.is_paused() {
                sink.pause();
                if is_music && let Err(error) = sink.try_seek(std::time::Duration::ZERO) {
                    debug!("The music cannot start over: {error}");
                }
            }
        } else if sink.is_paused() {
            sink.play();
        }
    }
}
