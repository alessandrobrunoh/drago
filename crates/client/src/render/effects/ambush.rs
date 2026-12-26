//! Close the jaws, shear across a cone or carry a plucked string out to its edge.
use std::f32::consts::TAU;

use bevy::prelude::Vec2;

use super::{FLIGHT_HEIGHT, Particle, live::Picture, stage::Stage};
use crate::{
    combat::{
        cast::ActiveSpell,
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::{atlas::Frame, frames},
    world::{
        grid::Map,
        iso::{LAYER_EFFECT, LAYER_GROUND_SIGNAL, to_screen},
    },
};

/// Acid is green, while `Stage` shows [`Look::Leaf`] with golden pollen.
const ACID: usize = Look::Leaf as usize;

/// A thrown knife turns on itself.
pub(super) fn knife(seconds: f32) -> &'static Frame {
    &frames::ARROWS[0][(seconds * 45.0) as usize % 16]
}

/// Smoke where someone disappears and where it comes back.
pub(super) fn vanish(stage: &mut Stage, feet: Vec2) {
    for i in 0..5 {
        let puff = Vec2::new((i - 2) as f32 * 5.0, (i % 2) as f32 * 9.0 + 4.0);
        let delay = i as f32 * 0.03;
        stage.play(&frames::DUST[0], feet + puff, LAYER_EFFECT, 0.4, delay);
    }
    stage.burst(Look::Dark, feet + Vec2::Y * 12.0, 14, 60.0);
}

/// The puddle of the vial: its rim stays, its bubbles swell and burst.
pub(super) fn acid(map: &Map, pictures: &mut Vec<Picture>, active: &ActiveSpell, radius: f32) {
    const RIM: usize = 28;
    const BUBBLES: usize = 26;
    let center = active.aim.point;
    for i in 0..RIM {
        let way = Vec2::from_angle(TAU * i as f32 / RIM as f32);
        let at = map.to_screen(center + way * radius);
        let drop = &frames::SPARKS[ACID][1 + i % 2];
        pictures.push(Picture::new(drop, at, LAYER_GROUND_SIGNAL + 1.0, 1.4));
    }
    for i in 0..BUBBLES {
        let share = (i as f32 + 0.5) / BUBBLES as f32;
        let place = center + Vec2::from_angle(i as f32 * 2.4) * radius * share.sqrt();
        let age = (active.elapsed * 1.6 + i as f32 * 0.37).fract();
        // From the smallest picture to the flash.
        let bubble = &frames::SPARKS[ACID][3 - (age * 4.0) as usize];
        let at = map.to_screen(place) + Vec2::Y * age * 6.0;
        pictures.push(Picture::new(bubble, at, LAYER_EFFECT, 1.0));
    }
}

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
        (SpellId::Drip, _) => {
            // The cut is small. What matters is what falls from it.
            stage.hit(Look::Slash, target, 0.0);
            for i in 0..5 {
                let drop = target + across * (i - 2) as f32 * 3.0;
                let life = 0.3 + i as f32 * 0.05;
                stage.emit(Look::Rage, drop, Vec2::Y * 25.0, -320.0, life);
            }
        }
        (SpellId::KnifeFan, _) => {
            stage.hit(Look::Slash, target, 0.0);
            // The knife bounces off, still turning.
            stage.spawn(Particle {
                at: target,
                velocity: Vec2::Y * 110.0 - forward * 45.0,
                pull: -520.0,
                age: 0.0,
                life: 0.4,
                frames: &frames::ARROWS[0],
            });
        }
        (SpellId::Emerge, Shape::Circle { radius }) => {
            // One blade runs the whole circle around who has just appeared.
            for i in 0..20 {
                let way = Vec2::from_angle(TAU * i as f32 / 20.0).rotate(area.direction);
                let rim = stage.map.to_screen(area.origin + way * radius);
                let delay = i as f32 * 0.011;
                let blade = &frames::SPARKS[Look::Slash as usize];
                stage.play(blade, rim, LAYER_EFFECT, 0.18, delay);
                if i % 2 == 0 {
                    let feet = target - Vec2::Y * FLIGHT_HEIGHT;
                    stage.emit(Look::Dark, feet, (rim - feet) / 0.25, 0.0, 0.25);
                }
            }
        }
        (SpellId::AcidVial, Shape::Circle { .. }) => {
            // The puddle is already there: each beat makes some of it boil over.
            for i in 0..5 {
                let point = stage.point_in(area);
                let at = stage.map.to_screen(point);
                let boil = &frames::IMPACTS[ACID];
                stage.play(boil, at, LAYER_EFFECT, 0.25, i as f32 * 0.05);
            }
        }
        (SpellId::HeavyArrow, _) => {
            // The feet plough the ground in the direction of the push.
            stage.hit(Look::Arrow, target, 0.0);
            stage.hit(Look::Stone, target, 0.05);
            let feet = target - Vec2::Y * FLIGHT_HEIGHT;
            for i in 0..6 {
                let side = if i % 2 == 0 { -4.0 } else { 4.0 };
                let at = feet + across * side + forward * (i * 4) as f32;
                stage.play(&frames::DUST[0], at, LAYER_EFFECT, 0.35, i as f32 * 0.04);
            }
        }
        (SpellId::TetherArrow, _) => {
            // A loop of cord falls around the feet and tightens.
            stage.hit(Look::Arrow, target, 0.0);
            for i in 0..12 {
                let way = Vec2::from_angle(TAU * i as f32 / 12.0);
                let loose = stage.map.to_screen(area.origin + way * 1.1);
                let tight = stage.map.to_screen(area.origin + way * 0.4);
                stage.spawn(Particle {
                    at: loose,
                    velocity: (tight - loose) / 0.35,
                    pull: 0.0,
                    age: 0.0,
                    life: 0.35,
                    frames: &frames::LINK[0],
                });
            }
        }
        (SpellId::HunterStep, _) => {
            // Torn leaves are still in the air along the way just run.
            let feet = target - Vec2::Y * FLIGHT_HEIGHT;
            for i in 0..12 {
                let side = across * ((i * 5 % 7) as f32 - 3.0) * 2.0;
                let at = feet - forward * (i * 6) as f32 + side;
                stage.spawn(Particle {
                    at: at + Vec2::Y * 8.0,
                    velocity: Vec2::Y * 22.0 - forward * 12.0,
                    pull: -70.0,
                    age: i as f32 * -0.02,
                    life: 0.5,
                    frames: &frames::SPARKS[Look::Leaf as usize],
                });
            }
        }
        _ => return false,
    }
    true
}
