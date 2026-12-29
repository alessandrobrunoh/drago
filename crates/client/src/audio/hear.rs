//! Which sound follows each event, and how loud it is.

use bevy::{
    platform::collections::{HashMap, HashSet},
    prelude::*,
};

use super::{Sound, Speaker};
use crate::{
    actors::{ActorKind, Position},
    combat::{
        cast::{Casting, CombatEvent},
        damage::Dead,
        definition::Look,
        effects::Cause,
        projectile::{flight, front},
        spells::{SpellId, StatusId},
    },
    dungeons::{Arriving, Fixture, masquerade::Gaze},
    gold::Gold,
    input::Notice,
    items::{
        catalog::{ItemId, NpcService, Source},
        chest::{AtChest, Chest, DungeonChest},
        crafting::AtCrafter,
        inventory::{Held, Inventory},
        sack::AtSack,
        vault::AtVault,
    },
    mounts::Riding,
    online::LocalPlayer,
    render::{
        dungeons::{FaceChanged, Unseen},
        sprites::{Blow, Footstep, attack_of, flies, is_big},
    },
    ui::{Pressed, inventory::InventoryWindow, settings::SettingsWindow},
    world::grid::{Ground, Map, Zone, tile_center},
};

/// Tiles at which a sound can no longer be heard.
const EARSHOT: f32 = 15.0;

/// Casts at least this long are heard while they are prepared.
const LONG_CAST: f32 = 0.9;

/// How loud something is for the player.
pub(super) fn loudness(ear: Vec2, at: Vec2) -> f32 {
    (1.0 - ear.distance(at) / EARSHOT).clamp(0.0, 1.0).powf(1.5)
}

/// Sound of a spell, with volume and speed.
fn spell_sound(spell: SpellId) -> (Sound, f32, f32) {
    match spell {
        // Runic weapons.
        SpellId::RunicSlice => (Sound::Swing, 0.7, 1.05),
        SpellId::RunicThrust => (Sound::Swing, 0.65, 1.3),
        SpellId::RunicDance => (Sound::Whirl, 0.8, 1.2),
        SpellId::RunicFlank => (Sound::Dash, 0.85, 1.15),
        SpellId::RunicOverhead => (Sound::HeavyHit, 0.95, 0.85),
        SpellId::RunicTidalPull => (Sound::Chain, 0.85, 0.75),
        SpellId::RunicWave => (Sound::Whirl, 0.85, 0.8),
        SpellId::RunicFury => (Sound::Rage, 0.7, 1.1),
        SpellId::RunicArrow => (Sound::Shot, 0.7, 1.05),
        SpellId::RunicRunningShot => (Sound::Shot, 0.75, 1.2),
        SpellId::RunicBackflip => (Sound::Dash, 0.65, 1.35),
        SpellId::RunicFan => (Sound::Shot, 0.9, 1.15),
        SpellId::RunicExplosiveArrows => (Sound::Fire, 0.6, 1.3),
        SpellId::RunicTrap => (Sound::Chain, 0.7, 1.4),
        SpellId::RunicSkyRain => (Sound::ArrowHit, 0.9, 0.85),
        SpellId::RunicDragonArrow => (Sound::Shot, 1.0, 0.65),
        SpellId::RunicOrb => (Sound::LightCast, 0.7, 0.95),
        SpellId::RunicSpark => (Sound::LightCast, 0.55, 1.5),
        SpellId::RunicBarrier => (Sound::Shield, 0.8, 1.1),
        SpellId::RunicCircle => (Sound::Holy, 0.7, 1.05),
        SpellId::RunicHalo => (Sound::Holy, 0.85, 1.2),
        SpellId::RunicLeap => (Sound::Dash, 0.85, 0.95),
        SpellId::RunicGrip => (Sound::Chain, 0.8, 1.1),
        SpellId::RunicCataclysm => (Sound::Explosion, 1.0, 0.75),
        // Ambush.
        SpellId::Prick => (Sound::Swing, 0.6, 1.4),
        SpellId::TwinCut => (Sound::Claw, 0.7, 1.3),
        SpellId::SmokeStep => (Sound::Dash, 0.85, 1.1),
        SpellId::DustThrow => (Sound::Silence, 0.7, 1.2),
        SpellId::DoubleBite => (Sound::Claw, 0.95, 0.85),
        SpellId::SideThorn => (Sound::ArrowHit, 0.9, 1.25),
        SpellId::CleanCut => (Sound::Swing, 0.95, 0.9),
        SpellId::RibShot => (Sound::Shot, 1.0, 0.85),
        SpellId::Chord => (Sound::LightCast, 0.95, 0.75),
        SpellId::Drip => (Sound::Claw, 0.6, 1.5),
        SpellId::KnifeFan => (Sound::Swing, 0.9, 1.5),
        SpellId::Emerge => (Sound::DarkCast, 0.85, 1.35),
        SpellId::AcidVial => (Sound::Burn, 0.4, 1.4),
        SpellId::HeavyArrow => (Sound::Shot, 0.9, 0.65),
        SpellId::TetherArrow => (Sound::Chain, 0.7, 1.45),
        SpellId::HunterStep => (Sound::Dash, 0.65, 1.4),
        SpellId::Slash => (Sound::Swing, 0.7, 1.0),
        SpellId::Thrust => (Sound::Swing, 0.65, 1.25),
        SpellId::Cleave => (Sound::Swing, 0.85, 0.8),
        SpellId::Charge => (Sound::Dash, 0.9, 0.75),
        SpellId::FuriousBlade => (Sound::Rage, 0.65, 1.2),
        SpellId::StunningBlow => (Sound::HeavyHit, 0.9, 1.0),
        SpellId::Whirlwind => (Sound::Whirl, 0.8, 1.0),
        // Steel.
        SpellId::MoonTide => (Sound::Whirl, 0.85, 1.25),
        SpellId::LavaFlow => (Sound::Fire, 0.95, 0.75),
        SpellId::Splinter => (Sound::Swing, 0.7, 0.95),
        SpellId::Notch => (Sound::HeavyHit, 0.75, 1.2),
        SpellId::RollingLog => (Sound::Quake, 0.7, 1.3),
        SpellId::Sap => (Sound::Heal, 0.7, 0.85),
        SpellId::Fell => (Sound::Slam, 1.0, 0.7),
        SpellId::Millstone => (Sound::Whirl, 0.9, 0.75),
        SpellId::StagRush => (Sound::Dash, 0.95, 0.9),
        SpellId::Riposte => (Sound::Swing, 0.7, 1.35),
        SpellId::Onslaught => (Sound::Dash, 0.9, 1.2),
        SpellId::CrossedGuard => (Sound::Shield, 0.8, 1.5),
        SpellId::ThrownBlade => (Sound::Whirl, 0.85, 1.4),
        SpellId::Stump => (Sound::Chop, 0.8, 0.8),
        SpellId::Bark => (Sound::Stone, 0.7, 0.75),
        SpellId::LowCut => (Sound::Swing, 0.85, 0.7),
        SpellId::WoodFever => (Sound::Rage, 0.85, 0.75),
        SpellId::Arrow => (Sound::Shot, 0.7, 1.0),
        SpellId::TripleArrow => (Sound::Shot, 0.9, 1.15),
        SpellId::SkyArrow => (Sound::ArrowHit, 0.95, 0.7),
        SpellId::QuickHand => (Sound::Dash, 0.55, 1.3),
        SpellId::ExplosiveArrows => (Sound::Fire, 0.6, 1.3),
        SpellId::ArrowRain => (Sound::ArrowHit, 0.9, 0.9),
        SpellId::PiercingArrow => (Sound::Shot, 1.0, 0.75),
        SpellId::Light => (Sound::LightCast, 0.7, 1.0),
        SpellId::HolyTouch => (Sound::LightCast, 0.55, 1.2),
        SpellId::HolyShield => (Sound::Shield, 0.8, 1.15),
        SpellId::Miracle => (Sound::Holy, 0.95, 0.8),
        SpellId::Heal => (Sound::Heal, 0.9, 1.0),
        SpellId::HealingDraught => (Sound::Heal, 0.8, 1.2),
        SpellId::StoneDraught => (Sound::Stone, 0.8, 1.0),
        SpellId::FireFlask => (Sound::Fire, 0.8, 1.35),
        SpellId::HolyCircle => (Sound::Holy, 0.7, 1.0),
        SpellId::Fireball => (Sound::Fire, 0.8, 1.2),
        SpellId::FireTongue => (Sound::Fire, 0.7, 1.4),
        SpellId::FirePool => (Sound::Burn, 0.45, 0.85),
        SpellId::FireWall => (Sound::Fire, 0.6, 0.8),
        SpellId::Meteor => (Sound::Explosion, 1.0, 0.8),
        // Dawn.
        SpellId::IceShard => (Sound::Frost, 0.65, 1.4),
        SpellId::Rime => (Sound::Frost, 0.5, 0.95),
        SpellId::IceSheet => (Sound::Stone, 0.75, 1.4),
        SpellId::WinterBreath => (Sound::Whirl, 0.7, 0.85),
        SpellId::Avalanche => (Sound::Quake, 0.95, 0.75),
        SpellId::Spire => (Sound::Slam, 0.9, 1.3),
        SpellId::Reflection => (Sound::Shield, 0.9, 0.85),
        SpellId::FirstSong => (Sound::Holy, 0.85, 1.3),
        SpellId::Vow => (Sound::Purify, 1.0, 0.8),
        SpellId::Snowball => (Sound::Frost, 0.55, 1.2),
        SpellId::IceCocoon => (Sound::Shield, 0.8, 1.4),
        SpellId::Shatter => (Sound::Stone, 0.9, 1.55),
        SpellId::Snowfall => (Sound::Frost, 0.35, 0.75),
        SpellId::Ray => (Sound::LightHit, 0.6, 1.2),
        SpellId::LightChain => (Sound::Heal, 0.75, 1.2),
        SpellId::Dazzle => (Sound::LightCast, 0.9, 1.5),
        SpellId::Penance => (Sound::LightHit, 0.9, 0.75),
        SpellId::HeavyBlow => (Sound::HeavyHit, 0.85, 0.8),
        SpellId::Shockwave => (Sound::Slam, 0.8, 1.2),
        SpellId::Chain => (Sound::Chain, 0.85, 1.0),
        SpellId::Earthquake => (Sound::Quake, 0.8, 0.85),
        SpellId::Taunt => (Sound::Rage, 0.8, 0.85),
        SpellId::Stomp => (Sound::Quake, 0.85, 1.15),
        // Weight.
        SpellId::BigCatch => (Sound::Chain, 0.95, 0.75),
        SpellId::Forging => (Sound::HeavyHit, 1.0, 0.7),
        SpellId::Picket => (Sound::Stone, 0.8, 1.3),
        SpellId::ShaftSweep => (Sound::Swing, 0.75, 0.85),
        SpellId::SpearTip => (Sound::Swing, 0.6, 1.35),
        SpellId::Standard => (Sound::Rage, 0.9, 1.1),
        SpellId::Toll => (Sound::Shield, 1.0, 0.6),
        SpellId::Vault => (Sound::Dash, 0.8, 1.15),
        SpellId::Dent => (Sound::Mine, 0.8, 0.8),
        SpellId::BrokenGround => (Sound::Quake, 0.6, 1.4),
        SpellId::IronVoice => (Sound::Roar, 0.5, 1.5),
        SpellId::Rebound => (Sound::HeavyHit, 0.9, 1.35),
        SpellId::DoubleTip => (Sound::Swing, 0.6, 1.5),
        SpellId::Javelin => (Sound::Shot, 0.9, 0.7),
        SpellId::SpearRing => (Sound::Slam, 0.8, 1.35),
        SpellId::Skewer => (Sound::Claw, 0.85, 0.8),
        SpellId::Claw => (Sound::Claw, 0.8, 1.0),
        SpellId::Scales => (Sound::Stone, 0.8, 1.15),
        SpellId::FireBreath => (Sound::Fire, 0.9, 1.0),
        SpellId::Purify => (Sound::Purify, 0.8, 1.0),
        SpellId::Purity => (Sound::Purify, 0.65, 1.2),
        SpellId::Inspiration => (Sound::LightCast, 0.7, 0.85),
        SpellId::ArcaneShield => (Sound::Shield, 0.75, 1.3),
        SpellId::BattleRoar => (Sound::Silence, 0.85, 1.0),
        SpellId::Barrier => (Sound::Shield, 0.9, 0.85),
        SpellId::ProtectionCircle => (Sound::Holy, 0.65, 0.9),
        SpellId::Spikes => (Sound::Stone, 0.75, 1.25),
        SpellId::Bloodthirst => (Sound::DarkCast, 0.8, 0.8),
        SpellId::Adrenaline => (Sound::Rage, 0.7, 1.35),
        SpellId::WarCry => (Sound::Rage, 0.9, 1.0),
        SpellId::StoneSkin => (Sound::Stone, 0.8, 0.9),
        SpellId::Regeneration => (Sound::Heal, 0.35, 1.3),
        SpellId::Sprint => (Sound::Dash, 0.8, 1.0),
        SpellId::Dodge => (Sound::Dash, 0.7, 1.25),
        SpellId::HeavyStep => (Sound::Slam, 0.7, 0.85),
        SpellId::LightStep => (Sound::LightCast, 0.6, 1.35),
        SpellId::Tailwind => (Sound::Whirl, 0.6, 1.25),
        SpellId::FrostField => (Sound::Frost, 0.9, 1.0),
        SpellId::Curse => (Sound::DarkCast, 0.7, 1.0),
        SpellId::CubClaw => (Sound::Claw, 0.7, 1.25),
        SpellId::WingBeat => (Sound::Whirl, 0.8, 0.8),
        SpellId::Flame => (Sound::Fire, 0.7, 1.2),
        SpellId::TailSweep => (Sound::Slam, 1.0, 1.0),
        SpellId::MeteorRain => (Sound::Explosion, 0.9, 1.0),
        SpellId::Roar => (Sound::Roar, 1.0, 1.0),
        SpellId::Heartbeat => (Sound::Explosion, 1.0, 0.65),
        SpellId::Embers => (Sound::Burn, 0.7, 0.8),
        SpellId::Pounce => (Sound::Dash, 0.6, 1.3),
        SpellId::Grasp => (Sound::Chain, 0.6, 0.7),
        SpellId::Drain => (Sound::DarkHit, 0.55, 0.75),
        SpellId::Bile => (Sound::Burn, 0.7, 1.1),
        SpellId::Rupture => (Sound::Explosion, 0.9, 1.25),
        SpellId::MirrorCut => (Sound::Swing, 0.9, 1.4),
        SpellId::MirrorStep => (Sound::Frost, 0.8, 1.35),
        SpellId::VainCurse => (Sound::DarkCast, 0.8, 0.85),
        SpellId::DustPuff => (Sound::DarkCast, 0.5, 1.4),
        SpellId::Gale => (Sound::Whirl, 0.9, 0.7),
        SpellId::SnuffingWings => (Sound::Slam, 0.9, 0.7),
        SpellId::Swoop => (Sound::Dash, 1.0, 0.7),
        SpellId::WingDust => (Sound::DarkCast, 0.7, 1.3),
        // Forge.
        SpellId::Quarrel => (Sound::Shot, 0.8, 0.85),
        SpellId::BarbedQuarrel => (Sound::ArrowHit, 0.8, 1.1),
        SpellId::Recoil => (Sound::Slam, 0.85, 1.1),
        SpellId::Snare => (Sound::Chain, 0.8, 1.3),
        SpellId::SiegeQuarrel => (Sound::Shot, 1.0, 0.6),
        SpellId::NailStorm => (Sound::Shot, 0.55, 1.35),
        SpellId::ForgeGust => (Sound::Fire, 1.0, 0.7),
        SpellId::EmberShower => (Sound::Burn, 0.6, 1.15),
        SpellId::BrokenLantern => (Sound::Explosion, 0.95, 1.1),
        SpellId::DoubleLatch => (Sound::Shot, 0.85, 1.25),
        SpellId::FlareBolt => (Sound::Fire, 0.75, 1.5),
        SpellId::Pavise => (Sound::Slam, 0.8, 1.35),
        SpellId::HotOil => (Sound::Burn, 0.85, 0.7),
        SpellId::Spark => (Sound::Fire, 0.5, 1.6),
        SpellId::EmberMantle => (Sound::Burn, 0.45, 1.0),
        SpellId::FlareUp => (Sound::Explosion, 0.85, 1.35),
        SpellId::FireLeap => (Sound::Fire, 0.95, 0.9),
        // Wild.
        SpellId::BlackEmber => (Sound::DarkCast, 0.6, 1.25),
        SpellId::Stain => (Sound::DarkHit, 0.55, 0.85),
        SpellId::EvilEye => (Sound::DarkCast, 0.75, 0.9),
        SpellId::Hollow => (Sound::Whirl, 0.8, 0.65),
        SpellId::Eclipse => (Sound::DarkHit, 0.8, 0.65),
        SpellId::TornPage => (Sound::Silence, 0.9, 0.8),
        SpellId::Flock => (Sound::Whirl, 0.85, 1.15),
        SpellId::Sprout => (Sound::Heal, 0.45, 1.3),
        SpellId::Spore => (Sound::LightCast, 0.5, 0.85),
        SpellId::Glade => (Sound::Heal, 0.4, 1.1),
        SpellId::Brambles => (Sound::Claw, 0.7, 0.75),
        SpellId::GreatOak => (Sound::Quake, 0.8, 1.2),
        SpellId::Swarm => (Sound::Whirl, 0.4, 1.45),
        SpellId::FairyRing => (Sound::Holy, 0.75, 1.2),
        SpellId::Leech => (Sound::DarkHit, 0.5, 1.3),
        SpellId::BlackMist => (Sound::Silence, 0.4, 0.65),
        SpellId::Theft => (Sound::Dash, 0.75, 0.75),
        SpellId::ShadeChain => (Sound::Chain, 0.7, 0.85),
        SpellId::VineWhip => (Sound::Swing, 0.7, 1.45),
        SpellId::LivingSap => (Sound::Heal, 0.7, 0.85),
        SpellId::Dandelion => (Sound::Whirl, 0.75, 1.35),
        SpellId::Moss => (Sound::Purify, 0.4, 0.75),
        // Tailor.
        SpellId::KindledMind => (Sound::Burn, 0.7, 1.35),
        SpellId::LifeThread => (Sound::Heal, 0.85, 1.2),
        SpellId::Quarry => (Sound::DarkCast, 0.7, 1.35),
        SpellId::ColdBlood => (Sound::Frost, 0.7, 0.8),
        SpellId::Whistle => (Sound::LightCast, 0.9, 1.6),
        SpellId::Chrysalis => (Sound::Heal, 0.45, 0.75),
        SpellId::RuneLining => (Sound::Shield, 0.45, 1.45),
        SpellId::PatchUp => (Sound::Heal, 0.85, 0.85),
        SpellId::Caltrops => (Sound::Chain, 0.4, 1.5),
        SpellId::SmokeScreen => (Sound::Silence, 0.4, 0.7),
        SpellId::Gust => (Sound::Whirl, 0.9, 1.05),
        SpellId::DewTrail => (Sound::LightHit, 0.4, 1.4),
        SpellId::StaticSteps => (Sound::LightHit, 0.55, 0.75),
        SpellId::Trip => (Sound::Hit, 0.85, 0.8),
        SpellId::OnTheTrail => (Sound::Dash, 0.85, 0.85),
        // Armorer.
        SpellId::Headbutt => (Sound::HeavyHit, 0.85, 1.35),
        SpellId::LoweredVisor => (Sound::Shield, 0.6, 1.5),
        SpellId::Rally => (Sound::Rage, 0.95, 0.7),
        SpellId::Lodestone => (Sound::Chain, 0.85, 0.6),
        SpellId::PlateBurst => (Sound::Explosion, 0.8, 1.45),
        SpellId::Bulwark => (Sound::Shield, 0.85, 1.0),
        SpellId::QuakeLeap => (Sound::Dash, 0.9, 0.65),
        SpellId::Furrow => (Sound::Quake, 0.7, 1.45),
        SpellId::Planted => (Sound::Stone, 0.6, 0.75),
        SpellId::WindWall => (Sound::Whirl, 0.85, 0.75),
        SpellId::CounterBeat => (Sound::Shield, 0.7, 1.6),
        SpellId::ShieldWall => (Sound::Shield, 0.95, 0.7),
    }
}

/// The two knocks of a heart that is about to beat: volume, speed and delay.
const KNOCKS: [(f32, f32, f32); 2] = [(1.0, 0.75, 0.0), (0.8, 0.6, 0.28)];

fn on_release(spell: SpellId) -> bool {
    // A projectile or a wave may miss or hit several times. Walls pulse every
    // 0.1 s, and a pavise is planted only once.
    let def = spell.def();
    flight(def).is_some()
        || front(def, 0.0).is_some()
        || def.motion.is_some()
        || matches!(spell, SpellId::FireWall | SpellId::Pavise | SpellId::Furrow)
}

fn attack_sound(look: Look) -> (Sound, f32, f32) {
    match look {
        Look::Slash => (Sound::Swing, 0.55, 1.15),
        Look::Arrow => (Sound::Shot, 0.55, 1.1),
        Look::Light => (Sound::LightCast, 0.5, 1.2),
        Look::Dark => (Sound::DarkCast, 0.55, 1.15),
        Look::Fire => (Sound::Fire, 0.45, 1.35),
        Look::Frost => (Sound::Frost, 0.5, 1.2),
        Look::Stone => (Sound::HeavyHit, 0.55, 1.15),
        Look::Rage => (Sound::Claw, 0.55, 1.1),
        Look::Leaf => (Sound::LightCast, 0.45, 0.9),
    }
}

fn hit_sound(look: Look) -> (Sound, f32, f32) {
    match look {
        Look::Slash => (Sound::Hit, 0.8, 1.0),
        Look::Arrow => (Sound::ArrowHit, 0.7, 1.0),
        Look::Light => (Sound::LightHit, 0.6, 1.0),
        Look::Dark => (Sound::DarkHit, 0.7, 1.0),
        Look::Fire => (Sound::Burn, 0.45, 1.2),
        Look::Frost | Look::Stone | Look::Rage | Look::Leaf => (Sound::Hit, 0.4, 0.85),
    }
}

pub(super) fn hear_combat(
    mut speaker: ResMut<Speaker>,
    mut events: MessageReader<CombatEvent>,
    player: Single<(Entity, &Position), With<LocalPlayer>>,
    characters: Query<&Position, Without<Unseen>>,
    attackers: Query<(&ActorKind, Option<&Held>, Option<&Riding>)>,
    // Even in the dark: whoever casts is about to be seen.
    casts: Query<(&Casting, &Position), Added<Casting>>,
) {
    let (player, ear) = *player;
    let attack_look = |source| {
        attackers
            .get(source)
            .ok()
            .and_then(|(kind, held, riding)| attack_of(*kind, held, riding))
            .map_or(Look::Slash, |attack| attack.look)
    };
    let near = |entity| {
        characters
            .get(entity)
            .map_or(0.0, |at| loudness(ear.0, at.0))
    };
    for (casting, at) in &casts {
        let def = casting.spell.def();
        if casting.spell == SpellId::Heartbeat {
            let near = loudness(ear.0, at.0);
            for (volume, speed, delay) in KNOCKS {
                speaker.cue(Sound::DragonStep, volume * near, speed, delay);
            }
        }
        if def.cast_time >= LONG_CAST {
            speaker.cue(Sound::Charge, 0.7 * loudness(ear.0, at.0), 1.0, 0.0);
        }
    }
    for event in events.read() {
        let ((sound, volume, speed), gain) = match *event {
            CombatEvent::Released { caster, spell, .. } if on_release(spell) => {
                (spell_sound(spell), near(caster))
            }
            CombatEvent::Step {
                spell, from, at, ..
            } if !on_release(spell) => {
                let gain = loudness(ear.0, at).max(loudness(ear.0, from));
                (spell_sound(spell), gain)
            }
            CombatEvent::Released { .. } | CombatEvent::Step { .. } => continue,
            CombatEvent::Interrupted { caster, .. } => ((Sound::Silence, 0.7, 0.75), near(caster)),
            CombatEvent::Attacked { source, .. } => {
                (attack_sound(attack_look(source)), near(source))
            }
            CombatEvent::Damaged {
                source,
                cause,
                target,
                ..
            } => {
                let hit = match cause {
                    Cause::Spell(spell) => hit_sound(spell.def().look),
                    Cause::Attack => hit_sound(source.map_or(Look::Slash, attack_look)),
                    Cause::Status(StatusId::Burning) => (Sound::Burn, 0.35, 0.95),
                    Cause::Status(_) => (Sound::DarkHit, 0.3, 1.2),
                    Cause::Reflection => (Sound::Hit, 0.45, 1.25),
                };
                if target == player && !matches!(cause, Cause::Status(_)) {
                    speaker.play(Sound::Hurt, 0.6);
                }
                (hit, near(target))
            }
            CombatEvent::Absorbed { target, .. } => ((Sound::Shield, 0.65, 0.7), near(target)),
            CombatEvent::Healed { target, .. } => ((Sound::Heal, 0.3, 1.4), near(target)),
            CombatEvent::Restored { target, .. } => ((Sound::LightHit, 0.4, 1.3), near(target)),
            CombatEvent::Burst { at, .. } => ((Sound::Explosion, 0.65, 1.3), loudness(ear.0, at)),
            CombatEvent::Shoved { target } => ((Sound::Dash, 0.4, 0.85), near(target)),
            CombatEvent::Purged { target } => ((Sound::DarkHit, 0.5, 0.8), near(target)),
            CombatEvent::Cleansed { target } => ((Sound::Purify, 0.45, 1.2), near(target)),
            CombatEvent::StatusApplied { .. } => continue,
        };
        speaker.cue(sound, volume * gain, speed, 0.0);
    }
}

pub(super) fn hear_steps(
    mut speaker: ResMut<Speaker>,
    mut steps: MessageReader<Footstep>,
    map: Res<Map>,
    player: Single<&Position, With<LocalPlayer>>,
) {
    for step in steps.read() {
        let near = loudness(player.0, step.at);
        if flies(step.kind) {
            // Only wings as wide as a room are heard.
            if is_big(step.kind) {
                speaker.cue(Sound::Whirl, 0.25 * near, 0.6, 0.0);
            }
            continue;
        }
        if is_big(step.kind) {
            speaker.cue(Sound::DragonStep, 0.8 * near, 1.0, 0.0);
            continue;
        }
        // The paws of the wolf sound like feet.
        let animal = match step.animal {
            Some(ItemId::Horse) => Some((Sound::Hoof, 0.42, 1.0)),
            Some(ItemId::VharokCub) => Some((Sound::DragonStep, 0.3, 1.4)),
            _ => None,
        };
        if let Some((sound, volume, speed)) = animal {
            speaker.cue(sound, volume * near, speed, 0.0);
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

/// An animal has come to who called it.
pub(super) fn hear_animals(
    mut speaker: ResMut<Speaker>,
    player: Single<&Position, With<LocalPlayer>>,
    riders: Query<&Position, Added<Riding>>,
) {
    for at in &riders {
        speaker.cue(Sound::MountCall, 0.6 * loudness(player.0, at.0), 1.0, 0.0);
    }
}

pub(super) fn hear_deaths(
    mut speaker: ResMut<Speaker>,
    player: Single<&Position, With<LocalPlayer>>,
    deaths: Query<(&ActorKind, &Position), (Added<Dead>, Without<Unseen>)>,
) {
    for (kind, at) in &deaths {
        let sound = match kind {
            ActorKind::Player => Sound::PlayerDeath,
            _ if is_big(*kind) => Sound::DragonDeath,
            _ => Sound::EnemyDeath,
        };
        speaker.cue(sound, 0.9 * loudness(player.0, at.0), 1.0, 0.0);
    }
}

pub(super) fn hear_chest(
    chest: Res<Chest>,
    others: Query<(Entity, &DungeonChest), Changed<DungeonChest>>,
    mut was_unlocked: Local<bool>,
    mut closed: Local<HashSet<Entity>>,
    mut speaker: ResMut<Speaker>,
) {
    if chest.is_unlocked && !*was_unlocked {
        speaker.play(Sound::ChestOpen, 0.9);
    }
    *was_unlocked = chest.is_unlocked;
    // Only those near the player are known here. One that was already open when
    // the player came makes no sound.
    for (entity, chest) in &others {
        if !chest.0.is_unlocked {
            closed.insert(entity);
        } else if closed.remove(&entity) {
            speaker.play(Sound::ChestOpen, 0.9);
        }
    }
}

/// The portals: somebody has just gone through one.
pub(super) fn hear_portals(
    mut speaker: ResMut<Speaker>,
    player: Single<&Position, With<LocalPlayer>>,
    arriving: Query<&Position, (Added<Arriving>, Without<Unseen>)>,
) {
    for at in &arriving {
        speaker.cue(Sound::MountCall, 0.6 * loudness(player.0, at.0), 0.7, 0.0);
    }
}

/// The Faceless: it stares at somebody, then glass breaks each time that a face
/// changes. Who is stared at hears it wherever they are.
pub(super) fn hear_faces(
    mut speaker: ResMut<Speaker>,
    mut changes: MessageReader<FaceChanged>,
    player: Single<(Entity, &Position), With<LocalPlayer>>,
    stares: Query<(&Gaze, &Position), Changed<Gaze>>,
) {
    let (player, ear) = *player;
    for (gaze, at) in &stares {
        let near = if gaze.0 == player {
            1.0
        } else {
            loudness(ear.0, at.0)
        };
        speaker.cue(Sound::Silence, 0.8 * near, 0.6, 0.0);
        speaker.cue(Sound::Charge, 0.7 * near, 1.3, 0.3);
    }
    for change in changes.read() {
        let near = loudness(ear.0, change.0);
        speaker.cue(Sound::Shield, 0.9 * near, 1.5, 0.0);
        speaker.cue(Sound::Frost, 0.8 * near, 1.6, 0.05);
    }
}

/// The braziers that somebody lights or puts out. Those just met are silent:
/// nobody touched them now.
pub(super) fn hear_braziers(
    mut speaker: ResMut<Speaker>,
    player: Single<&Position, With<LocalPlayer>>,
    braziers: Query<(Entity, &Fixture, &Position), Changed<Fixture>>,
    mut gone: RemovedComponents<Fixture>,
    mut known: Local<HashMap<Entity, bool>>,
) {
    for entity in gone.read() {
        known.remove(&entity);
    }
    for (entity, fixture, at) in &braziers {
        let Fixture::Brazier { is_lit } = *fixture else {
            continue;
        };
        if known.insert(entity, is_lit).is_none_or(|was| was == is_lit) {
            continue;
        }
        let near = loudness(player.0, at.0);
        if is_lit {
            speaker.cue(Sound::Fire, 0.6 * near, 0.9, 0.0);
        } else {
            speaker.cue(Sound::Burn, 0.5 * near, 0.6, 0.0);
        }
    }
}

/// The strokes of who gathers.
pub(super) fn hear_gathering(
    mut speaker: ResMut<Speaker>,
    mut blows: MessageReader<Blow>,
    map: Res<Map>,
    player: Single<&Position, With<LocalPlayer>>,
) {
    for blow in blows.read() {
        let Some(vein) = map.vein(blow.0) else {
            continue;
        };
        let (sound, volume, speed) = match vein.source {
            Source::Wood => (Sound::Chop, 0.6, 1.0),
            Source::Stone => (Sound::Mine, 0.6, 0.85),
            Source::Ore => (Sound::Mine, 0.6, 1.1),
        };
        let near = loudness(player.0, tile_center(blow.0));
        speaker.cue(sound, volume * near, speed, 0.0);
    }
}

/// Sound of a change in what the player owns. A gathered piece has none: its
/// blows were heard already.
pub(super) fn bag_sound(
    before: &Inventory,
    now: &Inventory,
    is_at_crafter: bool,
    is_at_chest: bool,
) -> Option<Sound> {
    let count = |inventory: &Inventory, id: ItemId| -> u32 {
        let same = inventory.items().filter(|(_, item)| item.id == id);
        same.map(|(_, item)| u32::from(item.count)).sum()
    };
    let has_gained = |is_wanted: fn(ItemId) -> bool| {
        ItemId::ALL
            .into_iter()
            .any(|id| is_wanted(id) && count(now, id) > count(before, id))
    };
    if is_at_crafter && has_gained(ItemId::is_craftable) {
        Some(Sound::Craft)
    } else if !is_at_chest && has_gained(|id| id.def().source.is_some()) {
        None
    } else {
        Some(Sound::Equip)
    }
}

type Owner = (
    Ref<'static, Inventory>,
    Ref<'static, Gold>,
    Option<&'static AtCrafter>,
    Has<AtChest>,
    Has<AtSack>,
);

pub(super) fn hear_interface(
    mut speaker: ResMut<Speaker>,
    mut pressed: MessageReader<Pressed>,
    mut notices: MessageReader<Notice>,
    player: Query<Owner, With<LocalPlayer>>,
    at_vault: Query<(), (With<LocalPlayer>, With<AtVault>)>,
    window: Res<InventoryWindow>,
    settings: Res<SettingsWindow>,
    mut were_open: Local<(bool, bool)>,
    mut was_at_sack: Local<bool>,
    mut owned: Local<Option<(Inventory, Gold)>>,
) {
    if pressed.read().count() > 0 {
        speaker.play(Sound::Button, 0.6);
    }
    if notices.read().count() > 0 {
        speaker.play(Sound::Error, 0.45);
    }
    match player.single() {
        Ok((inventory, gold, at, is_at_chest, is_at_sack)) => {
            let is_at_crafter = at.is_some_and(|at| at.0.def().is_crafter());
            let is_at_market = at.is_some_and(|at| at.0.def().opens.is_some());
            let is_at_repairer =
                at.is_some_and(|at| matches!(at.0.def().service, Some(NpcService::Repairs { .. })));
            // Whoever has just entered the world got nothing new.
            let is_new = inventory.is_changed() || gold.is_changed() || owned.is_none();
            let now = (Inventory::clone(&inventory), *gold);
            if is_new && let Some((bag, coins)) = owned.replace(now) {
                if *gold > coins {
                    speaker.play(Sound::Coins, 0.7);
                }
                let by_hand = is_at_chest || is_at_sack || is_at_market;
                // A repair that was paid sounds like the work of a smith.
                let is_repaired = is_at_repairer && *gold < coins;
                if bag != *inventory
                    && let Some(sound) = is_repaired
                        .then_some(Sound::Craft)
                        .or_else(|| bag_sound(&bag, &inventory, is_at_crafter, by_hand))
                {
                    speaker.play(sound, 0.7);
                }
            }
            if is_at_sack && !*was_at_sack {
                speaker.play(Sound::Sack, 0.7);
            }
            *was_at_sack = is_at_sack;
        }
        Err(_) => *owned = None,
    }
    let are_open = (window.is_open || !at_vault.is_empty(), settings.is_open);
    if are_open != *were_open {
        *were_open = are_open;
        speaker.play(Sound::Window, 0.5);
    }
}
