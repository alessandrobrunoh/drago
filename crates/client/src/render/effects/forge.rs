//! A driven wedge, a volley, a rolling front of fire and two kinds of falling slag.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    FLIGHT_HEIGHT, Particle,
    stage::{Stage, flight_frames},
};
use crate::{
    combat::{
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::frames,
    world::iso::{LAYER_EFFECT, to_screen},
};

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
            stage.play(&frames::EXPLOSION[0], target, LAYER_EFFECT, 0.45, 0.0);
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
        _ => return false,
    }
    true
}
