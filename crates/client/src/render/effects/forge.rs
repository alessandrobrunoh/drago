//! A driven wedge, a volley, a rolling front of fire and two kinds of falling slag.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    FLIGHT_HEIGHT, Particle,
    live::Picture,
    stage::{Stage, flight_frames},
};
use crate::{
    combat::{
        cast::{ActiveSpell, CombatEvent},
        definition::{Look, Shape},
        effects::Cause,
        shapes::Area,
        spells::SpellId,
    },
    render::{Drawn, frames},
    world::{
        grid::Map,
        iso::{LAYER_EFFECT, to_screen},
    },
};

/// Tiles reached by the picture of an explosion.
const EXPLOSION_REACH: f32 = 2.0;

fn explode(stage: &mut Stage, at: Vec2, radius: f32, life: f32) {
    let transform = Transform::from_translation(at.round().extend(LAYER_EFFECT))
        .with_scale(Vec3::splat(radius / EXPLOSION_REACH));
    stage.animate(&frames::EXPLOSION[0], transform, life, 0.0);
}

/// A column of flames where someone disappears and where it comes back.
pub(super) fn vanish(stage: &mut Stage, feet: Vec2) {
    for i in 0..6 {
        let at = feet + Vec2::Y * (i * 7) as f32;
        let delay = i as f32 * 0.03;
        stage.play(&frames::FLAMES[0], at, LAYER_EFFECT, 0.4, delay);
    }
}

/// Sparks left behind by the flare.
pub(super) fn tail(pictures: &mut Vec<Picture>, head: &Picture, active: &ActiveSpell) {
    let at = head.transform.translation.truncate();
    let way = to_screen(active.aim.direction).normalize_or_zero();
    for i in 1..=6 {
        let sway = (active.elapsed * 40.0 + i as f32 * 1.7).sin() * i as f32 * 0.6;
        let place = at - way * (i * 6) as f32 + way.perp() * sway;
        let spark = &frames::SPARKS[Look::Fire as usize][(i - 1) / 2 + 1];
        pictures.push(Picture::new(spark, place, LAYER_EFFECT, 1.0));
    }
}

/// What stays on the screen as long as the spell.
pub(super) fn lasting(
    map: &Map,
    pictures: &mut Vec<Picture>,
    active: &ActiveSpell,
    caster: Vec2,
    shape: Shape,
) {
    let time = active.elapsed;
    match shape {
        // The pavise, at the far end of the ground that it covers.
        Shape::Line { length, width } => {
            const COLUMNS: usize = 24;
            const ROWS: usize = 4;
            let way = active.aim.direction;
            let middle = active.aim.origin + way * length;
            let height = (time / 0.1).min(1.0) * 6.0;
            for column in 0..=COLUMNS {
                let share = column as f32 / COLUMNS as f32 - 0.5;
                let place = middle + way.perp() * width * share;
                let foot = map.to_screen(place);
                for row in 0..=ROWS {
                    // A bright edge above, and a row of studs in the middle.
                    let is_metal = row == ROWS || (row == 2 && column % 4 == 2);
                    let look = if is_metal { Look::Slash } else { Look::Stone };
                    let at = foot + Vec2::Y * (3.0 + row as f32 * height);
                    let plate = &frames::SPARKS[look as usize][1];
                    let scale = if is_metal { 1.2 } else { 2.0 };
                    // The metal goes over the planks of its own column.
                    let layer = map.depth(place) + row as f32 * 0.001;
                    pictures.push(Picture::new(plate, at, layer, scale));
                }
            }
        }
        // The mantle: two rings of embers that turn in opposite directions.
        Shape::Circle { radius } => {
            for (count, reach, speed) in [(18, 1.0, 1.4), (10, 0.6, -2.0)] {
                for i in 0..count {
                    let angle = TAU * i as f32 / count as f32 + time * speed;
                    let place = caster + Vec2::from_angle(angle) * radius * reach;
                    let at = map.to_screen(place) + Vec2::Y * 6.0;
                    let flame = &frames::FLAMES[0][((time * 13.0) as usize + i * 3) % 5];
                    pictures.push(Picture::new(flame, at, LAYER_EFFECT, 0.7));
                }
            }
        }
        _ => {}
    }
}

/// Only who burns bursts. It takes two blows, the heat and the burst.
pub(super) fn show_flare_ups(
    mut stage: Stage,
    mut events: MessageReader<CombatEvent>,
    characters: Query<&Drawn>,
) {
    let mut heated = Vec::new();
    for event in events.read() {
        let CombatEvent::Damaged {
            cause: Cause::Spell(SpellId::FlareUp),
            target,
            ..
        } = *event
        else {
            continue;
        };
        if !heated.contains(&target) {
            heated.push(target);
            continue;
        }
        if let Ok(drawn) = characters.get(target) {
            let at = stage.map.to_screen(drawn.0);
            explode(&mut stage, at, 1.0, 0.45);
            stage.burst(Look::Fire, at + Vec2::Y * FLIGHT_HEIGHT, 10, 85.0);
        }
    }
}

pub(super) fn show(
    stage: &mut Stage,
    spell: SpellId,
    area: &Area,
    source: Vec2,
    target: Vec2,
) -> bool {
    let chest = Vec2::Y * FLIGHT_HEIGHT;
    match (spell, area.shape) {
        (SpellId::SiegeQuarrel, _) => {
            // Each body struck sheds two splinters behind the passing head.
            let forward = to_screen(area.direction).normalize_or_zero();
            stage.hit(Look::Arrow, target + chest, 0.0);
            for side in [-1.0, 1.0] {
                let speed = forward * 110.0 + forward.perp() * side * 75.0;
                stage.spawn(Particle {
                    at: target + chest,
                    velocity: speed,
                    pull: -310.0,
                    age: 0.0,
                    life: 0.32,
                    frames: flight_frames(Look::Arrow, speed),
                });
            }
        }
        (SpellId::NailStorm, Shape::Cone { length, angle }) => {
            for i in 0..5 {
                let turn = ((i as f32 + stage.between(0.1, 0.9)) / 5.0 - 0.5) * angle.to_radians();
                let way = Vec2::from_angle(turn).rotate(area.direction);
                let end = stage.map.to_screen(area.origin + way * length);
                let travel = end - source;
                stage.spawn(Particle {
                    at: source + chest,
                    velocity: travel / 0.18,
                    pull: 0.0,
                    age: -0.02 * i as f32,
                    life: 0.18,
                    frames: flight_frames(Look::Arrow, travel),
                });
            }
        }
        (SpellId::ForgeGust, Shape::Cone { length, angle }) => {
            // A low dust front, followed by hot air curling upwards.
            for i in 0..17 {
                let turn = (i as f32 / 16.0 - 0.5) * angle.to_radians();
                let way = Vec2::from_angle(turn).rotate(area.direction);
                let end = stage.map.to_screen(area.origin + way * length);
                for hot in [false, true] {
                    stage.spawn(Particle {
                        at: source + chest * 0.5,
                        velocity: (end - source) / 0.38,
                        pull: if hot { 250.0 } else { -100.0 },
                        age: if hot { -0.08 } else { 0.0 },
                        life: 0.38,
                        frames: if hot {
                            &frames::FLAMES[0]
                        } else {
                            &frames::DUST[0]
                        },
                    });
                }
            }
        }
        (SpellId::EmberShower, Shape::Circle { .. }) => {
            for i in 0..7 {
                let point = stage.point_in(area);
                let at = stage.map.to_screen(point);
                let wait = i as f32 * 0.025;
                let drift = Vec2::new(-12.0, 60.0);
                stage.spawn(Particle {
                    at: at + drift,
                    velocity: -drift / 0.22,
                    pull: 0.0,
                    age: -wait,
                    life: 0.22,
                    frames: &frames::FLAMES[0],
                });
                stage.hit(Look::Fire, at, wait + 0.22);
            }
        }
        (SpellId::BrokenLantern, Shape::Circle { radius }) => {
            explode(stage, target, radius, 0.45);
            // Molten drops arc out from the broken cage and mark its perimeter.
            for i in 0..10 {
                let way = Vec2::from_angle(TAU * i as f32 / 10.0);
                let rim = stage.map.to_screen(area.origin + way * radius);
                stage.spawn(Particle {
                    at: target,
                    velocity: (rim - target) * 2.0 + Vec2::Y * 180.0,
                    pull: -720.0,
                    age: 0.0,
                    life: 0.5,
                    frames: &frames::ORBS[2],
                });
                stage.hit(Look::Fire, rim, 0.5);
            }
        }
        (SpellId::DoubleLatch, _) => {
            // The two latches snap, one after the other.
            let forward = to_screen(area.direction).normalize_or_zero();
            for (i, side) in [-1.0, 1.0].into_iter().enumerate() {
                let at = target + chest + forward.perp() * side * 5.0;
                stage.hit(Look::Arrow, at, i as f32 * 0.07);
                stage.emit(Look::Slash, at, forward * 90.0, -120.0, 0.25);
            }
        }
        (SpellId::FlareBolt, _) => {
            // It climbs over the head and opens there, where everybody sees it.
            const CLIMB: f32 = 0.25;
            stage.hit(Look::Fire, target + chest, 0.0);
            let sky = target + Vec2::Y * 52.0;
            stage.spawn(Particle {
                at: target + chest,
                velocity: (sky - target - chest) / CLIMB,
                pull: 0.0,
                age: 0.0,
                life: CLIMB,
                frames: &frames::ORBS[2],
            });
            stage.hit(Look::Light, sky, CLIMB);
            for i in 0..12 {
                let ray = Vec2::from_angle(TAU * i as f32 / 12.0);
                stage.spawn(Particle {
                    at: sky,
                    velocity: ray * 60.0,
                    pull: -70.0,
                    age: -CLIMB,
                    life: 0.6,
                    frames: &frames::SPARKS[Look::Fire as usize],
                });
            }
        }
        (SpellId::Pavise, Shape::Line { length, width }) => {
            // The wall is already there: each beat runs along its edge.
            let middle = area.origin + area.direction * length;
            for i in 0..=6 {
                let share = i as f32 / 6.0 - 0.5;
                let place = middle + area.direction.perp() * width * share;
                let at = stage.map.to_screen(place) + Vec2::Y * 27.0;
                let glint = &frames::SPARKS[Look::Slash as usize];
                stage.play(glint, at, LAYER_EFFECT, 0.14, i as f32 * 0.03);
            }
        }
        (SpellId::HotOil, Shape::Cone { length, angle }) => {
            // Thick drops fall in two rows and catch fire on the ground.
            const FALL: f32 = 0.24;
            const LIFT: f32 = 130.0;
            for (count, reach) in [(4, 0.5), (8, 0.95)] {
                for i in 0..count {
                    let share = (i as f32 + 0.5) / count as f32 - 0.5;
                    let way = Vec2::from_angle(share * angle.to_radians()).rotate(area.direction);
                    let end = stage.map.to_screen(area.origin + way * length * reach);
                    stage.spawn(Particle {
                        at: source + chest,
                        velocity: (end - source - chest) / FALL + Vec2::Y * LIFT,
                        pull: -2.0 * LIFT / FALL,
                        age: 0.0,
                        life: FALL,
                        frames: &frames::ORBS[2],
                    });
                    stage.play(&frames::FLAMES[0], end, LAYER_EFFECT, 0.7, FALL);
                }
            }
        }
        (SpellId::Spark, _) => {
            // A crooked thread of sparks from the hand to the enemy.
            let (from, to) = (source + chest, target + chest);
            let aside = (to - from).normalize_or_zero().perp();
            for i in 1..=9 {
                let share = i as f32 / 10.0;
                let bend = if i % 2 == 0 { -5.0 } else { 5.0 };
                let at = from.lerp(to, share) + aside * bend;
                let spark = &frames::SPARKS[Look::Fire as usize];
                stage.play(spark, at, LAYER_EFFECT, 0.18, share * 0.06);
            }
            stage.hit(Look::Fire, to, 0.06);
        }
        // The rings are already there.
        (SpellId::EmberMantle, _) => stage.burst(Look::Fire, target, 4, 55.0),
        (SpellId::FlareUp, Shape::Circle { radius }) => {
            // The heat passes over everybody. See also `show_flare_ups`.
            stage.wave(Look::Rage, target, radius);
            stage.rise(Look::Fire, target, 10);
        }
        (SpellId::FireLeap, Shape::Circle { radius }) => {
            // The ground catches fire in rings, from the feet outwards.
            for ring in 1..=3 {
                let count = ring * 6;
                for i in 0..count {
                    let way = Vec2::from_angle(TAU * i as f32 / count as f32);
                    let place = area.origin + way * radius * ring as f32 / 3.0;
                    let at = stage.map.to_screen(place) + Vec2::Y * 5.0;
                    let delay = (ring - 1) as f32 * 0.07;
                    stage.play(&frames::FLAMES[0], at, LAYER_EFFECT, 0.45, delay);
                }
            }
        }
        _ => return false,
    }
    true
}
