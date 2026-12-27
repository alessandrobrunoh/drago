//! The bell echoes, the anvil spits hot scale, the pennant unfurls and the line reels in.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    FLIGHT_HEIGHT, Particle,
    live::Picture,
    stage::{Stage, flight_frames},
};
use crate::{
    combat::{
        cast::ActiveSpell,
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::frames,
    world::{
        grid::Map,
        iso::{LAYER_EFFECT, to_screen},
    },
};

pub(super) fn show(
    stage: &mut Stage,
    spell: SpellId,
    area: &Area,
    source: Vec2,
    target: Vec2,
) -> bool {
    match (spell, area.shape) {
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
        (SpellId::Dent, Shape::Unit) => {
            // The plate caves in, then its splinters fall to the ground.
            let chest = target + Vec2::Y * FLIGHT_HEIGHT;
            stage.hit(Look::Stone, chest, 0.0);
            for i in 0..8 {
                let (sin, cos) = (TAU * i as f32 / 8.0).sin_cos();
                let rim = Vec2::new(cos * 12.0, sin * 9.0);
                let steel = &frames::SPARKS[Look::Slash as usize];
                stage.play(steel, chest + rim, LAYER_EFFECT + 1.0, 0.25, 0.05);
                stage.emit(Look::Slash, chest + rim, rim * 2.0, -260.0, 0.4);
            }
        }
        (SpellId::BrokenGround, Shape::Circle { radius }) => {
            // The slabs are always there: see [`slabs`]. Each beat shakes them.
            stage.wave(Look::Stone, target, radius);
            stage.burst(Look::Stone, target, 10, 70.0);
        }
        (SpellId::IronVoice, Shape::Circle { radius }) => {
            // The voice goes out in three arcs, each one wider.
            stage.wave(Look::Stone, target, radius);
            for (index, part) in [0.35, 0.65, 0.95].into_iter().enumerate() {
                for i in 0..20 {
                    let ray = Vec2::from_angle(TAU * i as f32 / 20.0) * (radius * part);
                    let at = target + to_screen(ray) + Vec2::Y * 8.0;
                    let steel = &frames::SPARKS[Look::Slash as usize];
                    stage.play(steel, at, LAYER_EFFECT, 0.35, index as f32 * 0.1);
                }
            }
            stage.hit(Look::Slash, target + Vec2::Y * 24.0, 0.0);
        }
        (SpellId::Rebound, Shape::Unit) => {
            // Splinters leap as far as the blow can.
            let chest = target + Vec2::Y * FLIGHT_HEIGHT;
            stage.hit(Look::Stone, chest, 0.0);
            for i in 0..8 {
                let ray = to_screen(Vec2::from_angle(TAU * i as f32 / 8.0) * 4.0);
                for trail in 0..3 {
                    stage.spawn(Particle {
                        at: chest,
                        velocity: ray / 0.32 + Vec2::Y * 80.0,
                        pull: -600.0,
                        age: -0.03 * trail as f32,
                        life: 0.32,
                        frames: &frames::SPARKS[Look::Light as usize],
                    });
                }
                stage.play(&frames::DUST[0], target + ray, LAYER_EFFECT, 0.25, 0.3);
            }
        }
        (SpellId::DoubleTip, Shape::Line { length, .. }) => {
            // Each thrust is a thread of light, as long as it reaches.
            for i in 1..=10 {
                let t = i as f32 / 10.0;
                let point = area.origin + area.direction * (length * t);
                let at = stage.map.to_screen(point) + Vec2::Y * (FLIGHT_HEIGHT * 0.8);
                stage.play(&frames::SPARKS[0], at, LAYER_EFFECT, 0.18, t * 0.06);
                if i == 10 {
                    stage.hit(Look::Slash, at, 0.06);
                }
            }
        }
        (SpellId::Javelin, Shape::Unit) => {
            // The farther it comes from, the more it breaks.
            let chest = target + Vec2::Y * FLIGHT_HEIGHT;
            stage.hit(Look::Arrow, chest, 0.0);
            let splinters = 4 + (source.distance(target) / 16.0) as usize;
            stage.burst(Look::Arrow, chest, splinters.min(20), 95.0);
        }
        (SpellId::SpearRing, Shape::Circle { radius }) => {
            // Twelve points leave the center together and stop at the rim.
            stage.wave(Look::Stone, target, radius);
            for i in 0..12 {
                let ray = to_screen(Vec2::from_angle(TAU * i as f32 / 12.0) * radius);
                let start = target + ray * 0.3 + Vec2::Y * 8.0;
                stage.spawn(Particle {
                    at: start,
                    velocity: ray * 0.7 / 0.2,
                    pull: 0.0,
                    age: 0.0,
                    life: 0.2,
                    frames: flight_frames(Look::Arrow, ray),
                });
                stage.play(&frames::DUST[0], target + ray, LAYER_EFFECT, 0.3, 0.18);
            }
        }
        (SpellId::Skewer, Shape::Line { length, .. }) => {
            // The point goes in to the end, and drags back what it took.
            let lift = Vec2::Y * (FLIGHT_HEIGHT * 0.8);
            for i in 1..=12 {
                let t = i as f32 / 12.0;
                let point = area.origin + area.direction * (length * t);
                let at = stage.map.to_screen(point);
                stage.play(&frames::SPARKS[0], at + lift, LAYER_EFFECT, 0.2, t * 0.08);
                stage.spawn(Particle {
                    at: at + lift,
                    velocity: to_screen(-area.direction * 2.0) / 0.3,
                    pull: 0.0,
                    age: -0.14,
                    life: 0.3,
                    frames: &frames::SPARKS[Look::Rage as usize],
                });
                if i == 12 {
                    stage.hit(Look::Rage, at + lift, 0.08);
                }
            }
        }
        _ => return false,
    }
    true
}

/// Ground in pieces, which jump at every beat of the spell.
pub(super) fn slabs(
    map: &Map,
    pictures: &mut Vec<Picture>,
    active: &ActiveSpell,
    layer: f32,
    radius: f32,
) {
    let every = active.spell.runic_def(active.rune).steps[1].at;
    let beat = (active.elapsed / every).fract();
    let hop = (1.0 - beat * 2.5).max(0.0);
    for ray in 0..9 {
        for ring in 1..=4 {
            // Cracks are never straight.
            let bend = if ring % 2 == 0 { 0.14 } else { -0.14 };
            let way = Vec2::from_angle(TAU * ray as f32 / 9.0 + bend);
            let place = active.aim.point + way * (radius * ring as f32 / 4.0);
            let at = map.to_screen(place) + Vec2::Y * (hop * (6 - ring) as f32);
            let kind = [0, 2][(ray + ring) % 2];
            let slab = &frames::IMPACTS[Look::Stone as usize][kind];
            pictures.push(Picture::new(slab, at, layer, 1.0));
        }
    }
}
