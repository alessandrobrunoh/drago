//! Which sound follows each event, and how loud it is.

use bevy::prelude::*;

use super::{Sound, Speaker};
use crate::{
    actors::{ActorKind, Position},
    combat::{
        cast::{Casting, CombatEvent},
        damage::Dead,
        definition::Look,
        spells::SpellId,
    },
    input::Notice,
    items::{catalog::ItemId, chest::Chest, inventory::Inventory},
    mounts::Riding,
    online::LocalPlayer,
    render::{effects::flight_time, sprites::Footstep},
    ui::{Pressed, inventory::InventoryWindow, settings::SettingsWindow},
    world::{
        grid::{Ground, Map, Zone},
        iso::to_screen,
    },
};

/// Tiles at which a sound can no longer be heard.
const EARSHOT: f32 = 15.0;

/// Casts at least this long are heard while they are prepared.
const LONG_CAST: f32 = 0.9;

/// How loud something is for the player.
pub(super) fn loudness(ear: Vec2, at: Vec2) -> f32 {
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
        SpellId::CubClaw => (Sound::Claw, 0.7, 1.25),
        SpellId::WingBeat => (Sound::Whirl, 0.8, 0.8),
        SpellId::Flame => (Sound::Fire, 0.7, 1.2),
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

pub(super) fn hear_combat(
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

pub(super) fn hear_steps(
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

pub(super) fn hear_chest(
    chest: Res<Chest>,
    mut was_unlocked: Local<bool>,
    mut speaker: ResMut<Speaker>,
) {
    if chest.is_unlocked && !*was_unlocked {
        speaker.play(Sound::ChestOpen, 0.9);
    }
    *was_unlocked = chest.is_unlocked;
}

pub(super) fn hear_interface(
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
