//! Damage and healing, written over who receives them.

use bevy::prelude::*;

use super::stage::{Stage, flight_time};
use crate::{
    actors::ActorKind,
    combat::{
        cast::CombatEvent,
        definition::{Look, School},
        effects::Cause,
        projectile,
        spells::SpellId,
    },
    items::inventory::{Held, Worn},
    mounts::Riding,
    online::LocalPlayer,
    render::{
        Drawn, Shake, Zoom,
        atlas::Atlas,
        dungeons::Unseen,
        scene::{lens::Lens, pixels_of_height},
        sprites::height,
    },
    settings::Settings,
    state::AppState,
    world::{
        grid::Map,
        iso::{LAYER_LABEL, to_screen},
    },
};

const NUMBER_TIME: f32 = 0.8;
/// How much larger a number appears, and the seconds it takes to settle.
const POP: f32 = 0.5;
const POP_TIME: f32 = 0.16;

#[derive(Component)]
pub(super) struct FloatingText {
    target: Entity,
    amount: f32,
    tint: Color,
    ground: Vec2,
    /// Pixels from the feet.
    offset: Vec2,
    /// Negative until the blow is seen.
    age: f32,
    drift: f32,
}

pub(super) fn show_numbers(
    mut commands: Commands,
    mut stage: Stage,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    settings: Res<Settings>,
    mut events: MessageReader<CombatEvent>,
    mut shake: ResMut<Shake>,
    // Who is hidden in the dark loses its numbers too.
    characters: Query<(&Drawn, &ActorKind, Has<LocalPlayer>, Has<Riding>), Without<Unseen>>,
    hands: Query<(&Held, &Worn)>,
    mut visible: Query<(&mut FloatingText, Entity, &Children)>,
    mut labels: Query<&mut Text2d>,
) {
    const PHYSICAL: Color = Color::srgb(1.0, 0.5, 0.1);
    const MAGIC: Color = Color::srgb(0.93, 0.44, 1.0);
    const HEALED: Color = Color::srgb(0.33, 1.0, 0.46);
    const MANA: Color = Color::srgb(0.3, 0.72, 1.0);
    const IMMUNE: Color = Color::srgb(0.7, 0.9, 1.0);
    // What is written over someone, a number but for the immune.
    let written = |color: Color, prefix: &str, amount: f32| {
        if color == IMMUNE {
            "Immune".to_owned()
        } else {
            format!("{prefix}{amount:.0}")
        }
    };

    let mut count = visible.iter().len();
    let mut totals = Vec::<(Entity, Color, f32, f32)>::new();
    for event in events.read() {
        let target = match *event {
            CombatEvent::Damaged { target, .. }
            | CombatEvent::Healed { target, .. }
            | CombatEvent::Absorbed { target, .. }
            | CombatEvent::Restored { target, .. }
            | CombatEvent::Shoved { target }
            | CombatEvent::Cleansed { target }
            | CombatEvent::Purged { target }
            | CombatEvent::Interrupted { caster: target, .. } => target,
            // Status icons and the spell and attack systems cover these events.
            CombatEvent::Released { .. }
            | CombatEvent::Step { .. }
            | CombatEvent::Attacked { .. }
            | CombatEvent::StatusApplied { .. }
            | CombatEvent::Burst { .. } => continue,
        };
        let Ok((drawn, kind, is_me, is_riding)) = characters.get(target) else {
            continue;
        };
        let feet = drawn.0;
        let mut delay = 0.0;
        let tall = height(*kind, is_riding) / pixels_of_height();
        let place = stage.stand(feet) + Vec3::Y * tall * 0.5;
        let (amount, color) = match *event {
            CombatEvent::Healed { amount, .. } => {
                stage.rise(Look::Light, feet, 3);
                (amount, HEALED)
            }
            CombatEvent::Restored { amount, .. } => {
                stage.rise(Look::Frost, feet, 4);
                (amount, MANA)
            }
            CombatEvent::Absorbed { amount, .. } => {
                stage.hit(Look::Frost, place);
                // Nothing to absorb: the blow broke on someone untouchable.
                let color = if amount > 0.0 { Color::WHITE } else { IMMUNE };
                (amount, color)
            }
            CombatEvent::Shoved { .. } => {
                stage.dust(Look::Stone, feet, 0.7, 5);
                continue;
            }
            CombatEvent::Interrupted { .. } => {
                stage.flash(Look::Dark, place, 0.8);
                stage.spray(Look::Rage, place, 9, 5.0);
                continue;
            }
            CombatEvent::Cleansed { .. } | CombatEvent::Purged { .. } => {
                let look = if matches!(event, CombatEvent::Purged { .. }) {
                    Look::Dark
                } else {
                    Look::Light
                };
                stage.rise(look, feet, 8);
                continue;
            }
            CombatEvent::Damaged {
                source,
                cause,
                school,
                amount,
                ..
            } => {
                let from = source
                    .and_then(|entity| characters.get(entity).ok())
                    .map_or(feet, |(drawn, ..)| drawn.0);
                match cause {
                    Cause::Spell(spell) => {
                        delay = flight_time(spell, from, feet);
                        if delay == 0.0 && projectile::flight(spell.def()).is_none() {
                            let swing =
                                matches!(spell, SpellId::Slash | SpellId::Claw | SpellId::CubClaw);
                            // The rune of who strikes gives its colour to the blow.
                            let rune = source
                                .and_then(|entity| hands.get(entity).ok())
                                .and_then(|(held, worn)| worn.rune_of(held));
                            let look = spell.runic_def(rune).look;
                            stage.after(if swing { 0.1 } else { 0.0 }, |stage| {
                                stage.hit(look, place);
                            });
                        }
                    }
                    Cause::Status(_) => {
                        let look = if school == School::Magic {
                            Look::Fire
                        } else {
                            Look::Rage
                        };
                        stage.rise(look, feet, 3);
                    }
                    Cause::Reflection => stage.hit(Look::Stone, place),
                    Cause::Attack => {}
                }
                if is_me {
                    shake.push(to_screen(feet - from).normalize_or_zero() * 2.5);
                    shake.add((amount / 250.0).clamp(0.25, 0.7));
                }
                let color = match school {
                    School::Physical => PHYSICAL,
                    School::Magic => MAGIC,
                };
                (amount, color)
            }
            _ => continue,
        };
        if !settings.shows_numbers {
            continue;
        }
        if let Some(total) = totals.iter_mut().find(|t| t.0 == target && t.1 == color) {
            total.2 += amount;
        } else {
            totals.push((target, color, amount, delay));
        }
    }

    for (target, color, amount, delay) in totals {
        let gain = color == HEALED || color == MANA;
        let prefix = if gain { "+" } else { "" };
        if let Some((mut text, entity, children)) = visible
            .iter_mut()
            .find(|(t, ..)| t.target == target && t.tint == color && t.age < 0.28)
        {
            text.amount += amount;
            for id in std::iter::once(entity).chain(children.into_iter().copied()) {
                if let Ok(mut label) = labels.get_mut(id) {
                    label.0 = written(color, prefix, text.amount);
                }
            }
            continue;
        }
        if count >= 80 {
            continue;
        }
        count += 1;
        let Ok((drawn, kind, _, is_riding)) = characters.get(target) else {
            continue;
        };
        let text = written(color, prefix, amount);
        let size = match amount {
            it if it >= 300.0 => 27.0,
            it if it >= 120.0 => 23.0,
            _ => 16.0,
        };
        let x = if color == MAGIC || color == MANA {
            12.0
        } else if color == Color::WHITE || color == IMMUNE {
            0.0
        } else {
            -12.0
        };
        let y = if gain {
            18.0
        } else if color == Color::WHITE || color == IMMUNE {
            9.0
        } else {
            0.0
        };
        let rise = height(*kind, is_riding) * 0.85 + y;
        let offset = Vec2::new(x, rise);
        let drift = stage.between(-9.0, 9.0);
        let font = atlas.font(size / zoom.scale);
        let under = layers(color).map(|(color, offset, depth)| {
            let at = offset * size / 16.0 / zoom.scale;
            (
                Text2d::new(text.clone()),
                font.clone(),
                TextColor(color),
                Transform::from_translation(at.extend(-0.002 * depth / zoom.scale)),
            )
        });
        commands.spawn((
            FloatingText {
                target,
                amount,
                tint: color,
                ground: drawn.0,
                offset,
                age: -delay,
                drift,
            },
            Text2d::new(text),
            // Drawn at the size it has on the window, to stay sharp.
            font,
            TextColor(color),
            Transform::from_xyz(0.0, 0.0, LAYER_LABEL).with_scale(Vec3::splat(zoom.scale)),
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
            Children::spawn(SpawnIter(under.into_iter())),
        ));
    }
}

/// What lies under a number, to give it a thickness: its colour, where it is moved
/// from it, in art pixels, and how far behind. The light from above on its upper
/// edge, its side in the shade, and a dark line that takes it off the ground.
fn layers(color: Color) -> [(Color, Vec2, f32); 3] {
    let own = color.to_srgba();
    let side = Srgba::rgb(own.red * 0.56, own.green * 0.24, own.blue * 0.34);
    [
        (
            color.mix(&Color::srgb(1.0, 0.98, 0.8), 0.7),
            Vec2::new(-0.2, 0.55),
            1.0,
        ),
        (side.into(), Vec2::new(0.25, -0.95), 2.0),
        (
            Color::srgba(0.07, 0.025, 0.03, 1.0),
            Vec2::new(0.5, -1.9),
            3.0,
        ),
    ]
}

pub(super) fn move_numbers(
    mut commands: Commands,
    time: Res<Time>,
    zoom: Res<Zoom>,
    (map, lens): (Res<Map>, Res<Lens>),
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
        let offset = text.offset + Vec2::new(text.drift, 20.0) * way;
        let at = lens.label(&map, text.ground, offset);
        transform.translation = at.extend(LAYER_LABEL);
        // It appears big and settles at once.
        let size = 1.0 + POP * (1.0 - text.age / POP_TIME).max(0.0).powi(2);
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
