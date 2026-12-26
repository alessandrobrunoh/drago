//! Close the jaws, shear across a cone or carry a plucked string out to its edge.
use bevy::prelude::Vec2;

use super::{Particle, stage::Stage};
use crate::{
    combat::{
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::frames,
    world::iso::to_screen,
};

pub(super) fn show(
    stage: &mut Stage,
    spell: SpellId,
    area: &Area,
    source: Vec2,
    target: Vec2,
) -> bool {
    let forward = to_screen(area.direction).normalize_or_zero();
    let across = forward.perp();
    match (spell, area.shape) {
        (SpellId::DoubleBite, _) => {
            for side in [-1.0, 1.0] {
                let jaw = across * side * 16.0;
                for tooth in -1..=1 {
                    let offset = forward * tooth as f32 * 6.0;
                    stage.emit(Look::Arrow, target + jaw + offset, -jaw / 0.1, 0.0, 0.1);
                    stage.emit(
                        Look::Rage,
                        target + offset,
                        (source - target) / 0.25,
                        0.0,
                        0.25,
                    );
                }
            }
            stage.hit(Look::Rage, target, 0.08);
        }
        (SpellId::SideThorn, _) => {
            // A needle through the flank, then two barbs spring backwards.
            for i in -4..=4 {
                let offset = across * i as f32 * 5.0;
                stage.hit(Look::Leaf, target + offset, (i + 4) as f32 * 0.018);
            }
            for side in [-1.0, 1.0] {
                let barb = forward * side - across;
                stage.emit(Look::Leaf, target + across * 18.0, barb * 80.0, 0.0, 0.22);
            }
        }
        (SpellId::CleanCut, Shape::Cone { length, angle }) => {
            for side in [-1.0, 1.0] {
                let turn = Vec2::from_angle(side * angle.to_radians() * 0.5);
                for i in 1..=14 {
                    let ray = area.direction * length * (i as f32 / 14.0);
                    let edge = to_screen(turn.rotate(ray));
                    stage.spawn(Particle {
                        at: target + edge,
                        velocity: (to_screen(ray) - edge) / 0.14,
                        pull: 0.0,
                        age: 0.0,
                        life: 0.18,
                        frames: &frames::SPARKS[Look::Slash as usize],
                    });
                }
            }
            stage.hit(
                Look::Light,
                target + to_screen(area.direction * length),
                0.14,
            );
        }
        (SpellId::RibShot, _) => {
            stage.hit(Look::Arrow, target, 0.0);
            // Fragments peel away in two ribs and fall back under the shaft.
            for side in [-1.0, 1.0] {
                for i in 1..=6 {
                    let t = i as f32 / 6.0;
                    let velocity = forward * (90.0 * t) + across * (side * 65.0 * (1.0 - t * t));
                    stage.emit(Look::Arrow, target, velocity, -240.0, 0.36);
                }
            }
        }
        (SpellId::Chord, Shape::Cone { length, angle }) => {
            // Each combat step plucks one continuous, expanding arc.
            for i in -12..=12 {
                let turn = Vec2::from_angle(angle.to_radians() * i as f32 / 24.0);
                let travel = to_screen(turn.rotate(area.direction) * length);
                stage.spawn(Particle {
                    at: target,
                    velocity: travel / 0.28,
                    pull: 0.0,
                    age: 0.0,
                    life: 0.28,
                    frames: &frames::ORBS[0],
                });
            }
        }
        _ => return false,
    }
    true
}
