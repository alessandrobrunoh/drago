//! Sounds. Like the drawing they only follow what happens. The files are written
//! by `tools/sounds`; tests and examples leave this plugin out and stay silent.

use bevy::{audio::Volume, prelude::*};

use crate::{
    actors::{ActorKind, Position, dragon::Dragon},
    combat::{
        cast::{Casting, CombatEvent},
        damage::{Dead, Shielded},
        definition::Look,
        spells::SpellId,
    },
    input::Notice,
    items::{chest::Chest, inventory::Inventory},
    online::LocalPlayer,
    render::{effects::flight_time, sprites::Footstep},
    settings::{LEVELS, Settings},
    state::AppState,
    ui::{Pressed, inventory::InventoryWindow, settings::SettingsWindow},
    world::{
        grid::{Ground, Map, Zone},
        iso::to_screen,
        random::Rng,
    },
};

/// Tiles at which a sound can no longer be heard.
const EARSHOT: f32 = 15.0;
/// Shortest time, in seconds, before the same sound can start again: together they would only be louder.
const REST: f32 = 0.045;
/// Sounds playing at the same time, loops excluded.
const VOICES: usize = 24;
/// Seconds to go from a piece of music to another.
const FADE: f32 = 1.8;
/// Casts at least this long are heard while they are prepared.
const LONG_CAST: f32 = 0.9;

macro_rules! sounds {
    ($($name:ident = $file:literal),+ $(,)?) => {
        /// Every sound, with the name of its file.
        #[derive(Clone, Copy, Debug, PartialEq, Eq)]
        #[repr(usize)]
        pub enum Sound { $($name),+ }

        impl Sound {
            pub const ALL: &'static [Self] = &[$(Self::$name),+];

            pub fn file(self) -> &'static str {
                match self { $(Self::$name => $file),+ }
            }
        }
    };
}

sounds! {
    Swing = "swing",
    Claw = "claw",
    Whirl = "whirl",
    Hit = "hit",
    HeavyHit = "heavy_hit",
    Hurt = "hurt",
    Shot = "shot",
    ArrowHit = "arrow_hit",
    LightCast = "light_cast",
    LightHit = "light_hit",
    Heal = "heal",
    Holy = "holy",
    Purify = "purify",
    DarkCast = "dark_cast",
    DarkHit = "dark_hit",
    Frost = "frost",
    Stone = "stone",
    Rage = "rage",
    Dash = "dash",
    Fire = "fire",
    Explosion = "explosion",
    Slam = "slam",
    Roar = "roar",
    Charge = "charge",
    StepGrass = "step_grass",
    StepStone = "step_stone",
    DragonStep = "dragon_step",
    EnemyDeath = "enemy_death",
    DragonDeath = "dragon_death",
    PlayerDeath = "player_death",
    ChestOpen = "chest_open",
    Equip = "equip",
    Window = "window",
    Button = "button",
    Error = "error",
    WindMeadow = "wind_meadow",
    WindForest = "wind_forest",
    WindRocks = "wind_rocks",
    WindAsh = "wind_ash",
    MusicExplore = "music_explore",
    MusicBoss = "music_boss",
}

/// Loops that go on for the whole game, silent when it is not their turn.
const LOOPS: [Sound; 6] = [
    Sound::WindMeadow,
    Sound::WindForest,
    Sound::WindRocks,
    Sound::WindAsh,
    Sound::MusicExplore,
    Sound::MusicBoss,
];

/// A sound to play after some seconds.
struct Cue {
    sound: Sound,
    delay: f32,
    volume: f32,
    speed: f32,
}

#[derive(Resource)]
struct Speaker {
    files: Vec<Handle<AudioSource>>,
    cues: Vec<Cue>,
    /// Seconds since each sound started.
    silence: Vec<f32>,
    rng: Rng,
}

impl FromWorld for Speaker {
    fn from_world(world: &mut World) -> Self {
        let assets = world.resource::<AssetServer>();
        Self {
            files: Sound::ALL
                .iter()
                .map(|sound| assets.load(format!("sounds/{}.wav", sound.file())))
                .collect(),
            cues: Vec::new(),
            silence: vec![REST; Sound::ALL.len()],
            rng: Rng::new(0x50D),
        }
    }
}

impl Speaker {
    /// Plays a sound that is not in the world, like those of the interface.
    fn play(&mut self, sound: Sound, volume: f32) {
        self.cue(sound, volume, 1.0, 0.0);
    }

    fn cue(&mut self, sound: Sound, volume: f32, speed: f32, delay: f32) {
        // Never exactly the same twice.
        let speed = speed * (0.94 + 0.12 * self.rng.unit());
        self.cues.push(Cue {
            sound,
            delay,
            volume,
            speed,
        });
    }
}

#[derive(Component)]
struct Voice;

#[derive(Component)]
struct Loop {
    sound: Sound,
    volume: f32,
}

pub struct SoundPlugin;

impl Plugin for SoundPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Speaker>()
            .add_systems(Startup, start_loops)
            .add_systems(
                Update,
                (
                    (hear_combat, hear_steps, hear_deaths, hear_chest)
                        .run_if(in_state(AppState::Playing)),
                    hear_interface,
                    play_cues,
                    mix_loops,
                )
                    .chain(),
            );
    }
}

fn start_loops(mut commands: Commands, speaker: Res<Speaker>) {
    for sound in LOOPS {
        commands.spawn((
            Loop { sound, volume: 0.0 },
            AudioPlayer(speaker.files[sound as usize].clone()),
            PlaybackSettings::LOOP.with_volume(Volume::Linear(0.0)),
        ));
    }
}

/// How loud something is for the player.
fn loudness(ear: Vec2, at: Vec2) -> f32 {
    (1.0 - ear.distance(at) / EARSHOT).clamp(0.0, 1.0).powf(1.5)
}

/// Sound of each step of a spell, with volume and speed.
fn spell_sound(spell: SpellId) -> (Sound, f32, f32) {
    match spell {
        SpellId::Slash => (Sound::Swing, 0.7, 1.0),
        SpellId::StunningBlow => (Sound::HeavyHit, 0.9, 1.0),
        SpellId::Whirlwind => (Sound::Whirl, 0.8, 1.0),
        SpellId::Arrow => (Sound::Shot, 0.7, 1.0),
        SpellId::ArrowRain => (Sound::ArrowHit, 0.9, 0.9),
        SpellId::PiercingArrow => (Sound::Shot, 1.0, 0.75),
        SpellId::Light => (Sound::LightCast, 0.7, 1.0),
        SpellId::Heal => (Sound::Heal, 0.9, 1.0),
        SpellId::HolyCircle => (Sound::Holy, 0.7, 1.0),
        SpellId::Claw => (Sound::Claw, 0.8, 1.0),
        SpellId::Scales => (Sound::Stone, 0.8, 1.15),
        SpellId::FireBreath => (Sound::Fire, 0.9, 1.0),
        SpellId::Purify => (Sound::Purify, 0.8, 1.0),
        SpellId::WarCry => (Sound::Rage, 0.9, 1.0),
        SpellId::StoneSkin => (Sound::Stone, 0.8, 0.9),
        SpellId::Regeneration => (Sound::Heal, 0.35, 1.3),
        SpellId::Sprint => (Sound::Dash, 0.8, 1.0),
        SpellId::FrostField => (Sound::Frost, 0.9, 1.0),
        SpellId::Curse => (Sound::DarkCast, 0.7, 1.0),
        SpellId::TailSweep => (Sound::Slam, 1.0, 1.0),
        SpellId::MeteorRain => (Sound::Explosion, 0.9, 1.0),
        SpellId::Roar => (Sound::Roar, 1.0, 1.0),
    }
}

fn hit_sound(look: Look) -> (Sound, f32) {
    match look {
        Look::Slash => (Sound::Hit, 0.8),
        Look::Arrow => (Sound::ArrowHit, 0.7),
        Look::Light => (Sound::LightHit, 0.6),
        Look::Dark => (Sound::DarkHit, 0.7),
        Look::Fire | Look::Frost | Look::Stone | Look::Rage => (Sound::Hit, 0.4),
    }
}

fn hear_combat(
    mut speaker: ResMut<Speaker>,
    mut events: MessageReader<CombatEvent>,
    player: Single<(Entity, &Position), With<LocalPlayer>>,
    characters: Query<&Position>,
    casts: Query<(&Casting, &Position), Added<Casting>>,
) {
    let (player, ear) = *player;
    for (casting, at) in &casts {
        let def = casting.spell.def();
        if def.cast_time >= LONG_CAST {
            speaker.cue(Sound::Charge, 0.7 * loudness(ear.0, at.0), 1.0, 0.0);
        }
    }
    for event in events.read() {
        match *event {
            CombatEvent::Step {
                spell, from, at, ..
            } => {
                let (sound, volume, speed) = spell_sound(spell);
                let near = loudness(ear.0, at).max(loudness(ear.0, from));
                speaker.cue(sound, volume * near, speed, 0.0);
            }
            CombatEvent::Damaged {
                source,
                spell,
                target,
                ..
            } => {
                let Ok(to) = characters.get(target) else {
                    continue;
                };
                let from = characters.get(source).unwrap_or(to);
                let delay = flight_time(spell, to_screen(from.0), to_screen(to.0));
                let (sound, volume) = hit_sound(spell.def().look);
                speaker.cue(sound, volume * loudness(ear.0, to.0), 1.0, delay);
                if target == player {
                    speaker.cue(Sound::Hurt, 0.6, 1.0, delay);
                }
            }
            _ => {}
        }
    }
}

fn hear_steps(
    mut speaker: ResMut<Speaker>,
    mut steps: MessageReader<Footstep>,
    map: Res<Map>,
    player: Single<&Position, With<LocalPlayer>>,
) {
    for step in steps.read() {
        let near = loudness(player.0, step.at);
        if step.kind == ActorKind::Dragon {
            speaker.cue(Sound::DragonStep, 0.8 * near, 1.0, 0.0);
            continue;
        }
        let is_hard = map.tile_at(step.at).is_some_and(|tile| {
            tile.ground() != Ground::Wild || matches!(tile.zone(), Zone::Rocks | Zone::Ash)
        });
        let sound = if is_hard {
            Sound::StepStone
        } else {
            Sound::StepGrass
        };
        let volume = if step.kind == ActorKind::Player {
            0.32
        } else {
            0.16
        };
        speaker.cue(sound, volume * near, 1.0, 0.0);
    }
}

fn hear_deaths(
    mut speaker: ResMut<Speaker>,
    player: Single<&Position, With<LocalPlayer>>,
    deaths: Query<(&ActorKind, &Position), Added<Dead>>,
) {
    for (kind, at) in &deaths {
        let sound = match kind {
            ActorKind::Player => Sound::PlayerDeath,
            ActorKind::Dragon => Sound::DragonDeath,
            _ => Sound::EnemyDeath,
        };
        speaker.cue(sound, 0.9 * loudness(player.0, at.0), 1.0, 0.0);
    }
}

fn hear_chest(chest: Res<Chest>, mut was_unlocked: Local<bool>, mut speaker: ResMut<Speaker>) {
    if chest.is_unlocked && !*was_unlocked {
        speaker.play(Sound::ChestOpen, 0.9);
    }
    *was_unlocked = chest.is_unlocked;
}

fn hear_interface(
    mut speaker: ResMut<Speaker>,
    mut pressed: MessageReader<Pressed>,
    mut notices: MessageReader<Notice>,
    inventory: Query<Ref<Inventory>, With<LocalPlayer>>,
    window: Res<InventoryWindow>,
    settings: Res<SettingsWindow>,
    mut were_open: Local<(bool, bool)>,
) {
    if pressed.read().count() > 0 {
        speaker.play(Sound::Button, 0.6);
    }
    if notices.read().count() > 0 {
        speaker.play(Sound::Error, 0.45);
    }
    if inventory
        .iter()
        .any(|inventory| inventory.is_changed() && !inventory.is_added())
    {
        speaker.play(Sound::Equip, 0.7);
    }
    let are_open = (window.is_open, settings.is_open);
    if are_open != *were_open {
        *were_open = are_open;
        speaker.play(Sound::Window, 0.5);
    }
}

fn play_cues(
    mut commands: Commands,
    time: Res<Time<Real>>,
    settings: Res<Settings>,
    mut speaker: ResMut<Speaker>,
    voices: Query<(), With<Voice>>,
) {
    let seconds = time.delta_secs();
    let level = gain(settings.effects);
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

/// Ears are not linear: half the level must sound half as loud.
fn gain(level: u8) -> f32 {
    (f32::from(level) / f32::from(LEVELS)).powi(2)
}

fn mix_loops(
    time: Res<Time<Real>>,
    settings: Res<Settings>,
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
            gain(settings.music)
        } else if Some(track.sound) == wind {
            0.5 * gain(settings.effects)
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::*;

    #[test]
    fn every_sound_has_its_file() {
        let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../apps/client/assets/sounds");
        for sound in Sound::ALL {
            let file = folder.join(sound.file()).with_extension("wav");
            assert!(file.is_file(), "{} is missing", file.display());
        }
    }

    #[test]
    fn sounds_fade_with_the_distance() {
        let near = loudness(Vec2::ZERO, Vec2::X);
        let far = loudness(Vec2::ZERO, Vec2::X * 10.0);
        assert!(near > far && far > 0.0);
        assert_eq!(loudness(Vec2::ZERO, Vec2::X * 20.0), 0.0);
    }
}
