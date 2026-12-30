//! Sounds. Like the drawing they only follow what happens. The files are written
//! by `tools/sounds`; tests and examples leave this plugin out and stay silent.

mod hear;
mod mix;

use bevy::{audio::Volume, prelude::*};

use crate::{state::AppState, world::random::Rng};
use hear::{
    hear_animals, hear_braziers, hear_chest, hear_combat, hear_deaths, hear_faces, hear_gathering,
    hear_interface, hear_portals, hear_steps,
};
use mix::{REST, mix_loops, play_cues};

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
    ArcaneCast = "arcane_cast",
    ArcaneHit = "arcane_hit",
    Frost = "frost",
    Stone = "stone",
    Rage = "rage",
    Dash = "dash",
    Fire = "fire",
    Burn = "burn",
    Shield = "shield",
    Chain = "chain",
    Quake = "quake",
    Silence = "silence",
    Explosion = "explosion",
    Slam = "slam",
    Roar = "roar",
    Charge = "charge",
    StepGrass = "step_grass",
    StepStone = "step_stone",
    DragonStep = "dragon_step",
    Hoof = "hoof",
    MountCall = "mount_call",
    EnemyDeath = "enemy_death",
    DragonDeath = "dragon_death",
    PlayerDeath = "player_death",
    ChestOpen = "chest_open",
    Sack = "sack",
    Coins = "coins",
    Equip = "equip",
    Chop = "chop",
    Mine = "mine",
    Craft = "craft",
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
                    (
                        hear_combat,
                        hear_steps,
                        hear_animals,
                        hear_deaths,
                        hear_chest,
                        hear_portals,
                        hear_braziers,
                        hear_gathering,
                        hear_faces,
                    )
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

#[cfg(test)]
mod tests {
    use std::path::Path;

    use super::{
        hear::{bag_sound, loudness},
        *,
    };
    use crate::items::{
        catalog::{ItemId, Slot},
        inventory::{Inventory, Item, Place},
    };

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

    #[test]
    fn the_bag_sounds_like_what_changed_in_it() {
        let before = Inventory::default();

        let mut gathered = before.clone();
        gathered.add(Item::new(ItemId::LightWood));
        assert_eq!(bag_sound(&before, &gathered, false, false), None);
        // From the chest somebody takes it by hand.
        assert_eq!(
            bag_sound(&before, &gathered, false, true),
            Some(Sound::Equip)
        );

        let mut crafted = gathered.clone();
        crafted.take(ItemId::LightWood, 1);
        crafted.add(Item::new(ItemId::Axe));
        assert_eq!(
            bag_sound(&gathered, &crafted, true, false),
            Some(Sound::Craft)
        );
        assert_eq!(
            bag_sound(&gathered, &crafted, false, false),
            Some(Sound::Equip)
        );

        let mut undressed = before.clone();
        let free = before.first_free().expect("there is room in the bag");
        undressed.swap(Place::Equipped(Slot::Helmet), free, None);
        assert_eq!(
            bag_sound(&before, &undressed, true, false),
            Some(Sound::Equip)
        );
    }
}
