//! Damage and healing, written over who receives them.

use bevy::prelude::*;

use super::{
    FloatingText, NUMBER_TIME,
    stage::{Stage, flight_time},
};
use crate::{
    actors::ActorKind,
    combat::{cast::CombatEvent, definition::Look, spells::SpellId},
    mounts::Riding,
    online::LocalPlayer,
    render::{Drawn, Shake, Zoom, sprites::height},
    settings::Settings,
    state::AppState,
    world::iso::LAYER_LABEL,
};

pub(super) fn show_numbers(
    mut stage: Stage,
    zoom: Res<Zoom>,
    settings: Res<Settings>,
    mut events: MessageReader<CombatEvent>,
    mut shake: ResMut<Shake>,
    characters: Query<(&Drawn, &ActorKind, Has<LocalPlayer>, Has<Riding>)>,
) {
    const HURT: Color = Color::srgb(1.0, 0.36, 0.32);
    const DEALT: Color = Color::srgb(1.0, 0.95, 0.82);
    const GREAT: Color = Color::srgb(1.0, 0.78, 0.25);
    const HEALED: Color = Color::srgb(0.5, 0.95, 0.45);
    const BUFF: Color = Color::srgb(0.55, 0.85, 1.0);
    const DEBUFF: Color = Color::srgb(0.85, 0.55, 1.0);

    for event in events.read() {
        let (target, text, color, size) = match *event {
            CombatEvent::Damaged { target, amount, .. } => {
                let is_great = amount >= 120.0;
                let color = match characters.get(target) {
                    Ok((_, _, true, _)) => HURT,
                    _ if is_great => GREAT,
                    _ => DEALT,
                };
                let size = if is_great { 13.0 } else { 9.0 };
                (target, format!("{amount:.0}"), color, size)
            }
            CombatEvent::Healed { target, amount } => {
                (target, format!("+{amount:.0}"), HEALED, 9.0)
            }
            CombatEvent::StatusApplied { target, status } => {
                let color = if status.is_debuff { DEBUFF } else { BUFF };
                (target, status.name.to_owned(), color, 8.0)
            }
            CombatEvent::Cleansed { target } => (target, "Purificato".to_owned(), BUFF, 8.0),
            CombatEvent::Released { .. } | CombatEvent::Step { .. } => continue,
        };
        let Ok((drawn, kind, is_me, is_riding)) = characters.get(target) else {
            continue;
        };
        let height = height(*kind, is_riding);
        let feet = stage.map.to_screen(drawn.0);
        let mut delay = 0.0;
        match *event {
            CombatEvent::Healed { .. } => stage.rise(Look::Light, feet, 6),
            CombatEvent::Damaged {
                source,
                spell,
                amount,
                ..
            } => {
                let from = characters
                    .get(source)
                    .map_or(feet, |(drawn, ..)| stage.map.to_screen(drawn.0));
                delay = flight_time(spell, from, feet);
                // Arrows and orbs show their own blow when they arrive.
                if delay == 0.0 {
                    let place = feet + Vec2::new(0.0, height * 0.45);
                    // After the trail of the blade, not on top of it.
                    let is_swing =
                        matches!(spell, SpellId::Slash | SpellId::Claw | SpellId::CubClaw);
                    let wait = if is_swing { 0.1 } else { 0.0 };
                    stage.hit(spell.def().look, place, wait);
                }
                if is_me {
                    shake.push((feet - from).normalize_or_zero() * 2.5);
                    shake.add((amount / 250.0).clamp(0.25, 0.7));
                }
            }
            _ => {}
        }
        // Names of statuses stay above the numbers.
        let is_name = matches!(
            event,
            CombatEvent::StatusApplied { .. } | CombatEvent::Cleansed { .. }
        );
        if !settings.shows_numbers && !is_name {
            continue;
        }
        let rise = if is_name { 14.0 } else { 0.0 };
        let shift = Vec2::new(stage.between(-9.0, 9.0), rise + stage.between(0.0, 6.0));
        let at = feet + Vec2::new(0.0, height * 0.85) + shift;
        let drift = if is_name {
            0.0
        } else {
            stage.between(-12.0, 12.0)
        };
        let font = stage.atlas.font(size / zoom.scale);
        let shadow = stage.atlas.text_shadow(text.clone(), size, zoom.scale);
        stage.commands.spawn((
            FloatingText {
                at,
                age: -delay,
                drift,
            },
            Text2d::new(text),
            // Drawn at the size it has on the window, to stay sharp.
            font,
            TextColor(color),
            Transform::from_translation(at.extend(LAYER_LABEL)).with_scale(Vec3::splat(zoom.scale)),
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
            children![shadow],
        ));
    }
}

pub(super) fn move_numbers(
    mut commands: Commands,
    time: Res<Time>,
    zoom: Res<Zoom>,
    mut texts: Query<(
        Entity,
        &mut FloatingText,
        &mut Transform,
        &mut TextColor,
        &mut Visibility,
        &Children,
    )>,
    mut shadows: Query<&mut TextColor, Without<FloatingText>>,
) {
    for (entity, mut text, mut transform, mut color, mut visibility, parts) in &mut texts {
        text.age += time.delta_secs();
        if text.age < 0.0 {
            continue;
        }
        let part = text.age / NUMBER_TIME;
        if part >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        // Fast at first, then almost still.
        let way = 1.0 - (1.0 - part).powi(3);
        transform.translation.x = text.at.x + text.drift * way;
        transform.translation.y = text.at.y + 20.0 * way;
        // It appears big and settles at once.
        let size = 1.0 + 0.7 * (1.0 - part * 7.0).max(0.0);
        transform.scale = Vec3::splat(zoom.scale * size);
        let strength = ((1.0 - part) * 3.0).min(1.0);
        color.0.set_alpha(strength);
        // Faster than the text, or the number would turn dark while it fades.
        for part in parts {
            if let Ok(mut shadow) = shadows.get_mut(*part) {
                shadow.0.set_alpha(strength * strength * 0.9);
            }
        }
    }
}
