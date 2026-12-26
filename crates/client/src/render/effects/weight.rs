//! The bell echoes, the anvil spits hot scale, the pennant unfurls and the line reels in.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{FLIGHT_HEIGHT, Particle, stage::Stage};
use crate::{
    combat::{
        definition::{Look, Shape},
        spells::SpellId,
    },
    render::frames,
    world::iso::{LAYER_EFFECT, to_screen},
};

pub(super) fn show(
    stage: &mut Stage,
    spell: SpellId,
    shape: Shape,
    source: Vec2,
    target: Vec2,
) -> bool {
    match (spell, shape) {
        (SpellId::Toll, Shape::Circle { radius }) => {
            // Each beat leaves a smaller echo above the ground.
            stage.wave(Look::Light, target, radius);
            for height in [8.0, 16.0] {
                stage.wave(
                    Look::Stone,
                    target + Vec2::Y * height,
                    radius - height / 6.0,
                );
            }
        }
        (SpellId::Forging, Shape::Circle { radius }) => {
            stage.wave(Look::Stone, target, radius);
            for i in 0..12 {
                let ray = to_screen(Vec2::from_angle(TAU * i as f32 / 12.0) * radius);
                stage.hit(Look::Stone, target + ray, 0.24);
                stage.emit(
                    Look::Fire,
                    target,
                    ray / 0.24 + Vec2::Y * 90.0,
                    -750.0,
                    0.24,
                );
            }
        }
        (SpellId::Standard, Shape::Circle { radius }) => {
            stage.wave(Look::Rage, target, radius);
            stage.play(&frames::PILLAR[0], target, LAYER_EFFECT, 0.9, 0.0);
            for i in 0..12 {
                let x = i as f32 * 3.0;
                let crest = target + Vec2::new(x, 38.0 + (x * 0.22).sin() * 4.0);
                for row in 0..3 {
                    stage.spawn(Particle {
                        at: crest - Vec2::Y * (row * 4) as f32,
                        velocity: Vec2::new(7.0, 5.0),
                        pull: 0.0,
                        age: -x * 0.008,
                        life: 0.7,
                        frames: &frames::SPARKS[Look::Rage as usize],
                    });
                }
            }
        }
        (SpellId::BigCatch, Shape::Unit) => {
            let chest = Vec2::Y * FLIGHT_HEIGHT;
            stage.hit(Look::Arrow, target + chest, 0.0);
            let line = source - target;
            for i in 0..16 {
                let knot = line * (i as f32 / 16.0);
                stage.emit(
                    Look::Slash,
                    target + chest + knot,
                    (line - knot) / 0.32,
                    0.0,
                    0.32,
                );
            }
        }
        _ => return false,
    }
    true
}
