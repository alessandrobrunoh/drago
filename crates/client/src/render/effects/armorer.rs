//! Spells of the plates: steel that locks, flies off and is thrust into the ground.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{FLIGHT_HEIGHT, Particle, live::Picture, stage::Stage};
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
        iso::{LAYER_EFFECT, LAYER_GROUND_SIGNAL},
    },
};

/// Height of the face, in art pixels.
const FACE: f32 = 26.0;

/// One step of a spell. False leaves it to the common pictures.
pub(super) fn show(
    stage: &mut Stage,
    spell: SpellId,
    area: &Area,
    source: Vec2,
    target: Vec2,
) -> bool {
    let chest = Vec2::Y * FLIGHT_HEIGHT;
    let face = Vec2::Y * FACE;
    match (spell, area.shape) {
        (SpellId::Headbutt, _) => {
            // From helmet to helmet, then the sparks of the steel fall down.
            let way = target - source;
            for i in 0..6 {
                let start = source + face + way * (i as f32 / 12.0);
                stage.emit(Look::Slash, start, way * 4.0, 0.0, 0.14);
            }
            stage.hit(Look::Stone, target + face, 0.08);
            stage.burst(Look::Light, target + face, 9, 80.0);
        }
        (SpellId::LoweredVisor, _) => {
            // A bar of steel slides down to the eyes and locks.
            for i in -3..=3 {
                stage.spawn(Particle {
                    at: target + face + Vec2::new(i as f32 * 3.0, 20.0),
                    velocity: Vec2::NEG_Y * 100.0,
                    pull: 0.0,
                    age: 0.0,
                    life: 0.2,
                    frames: &frames::SPARKS[Look::Slash as usize][..1],
                });
            }
            for side in [-1.0, 1.0] {
                stage.hit(Look::Slash, target + face + Vec2::X * side * 7.0, 0.2);
            }
        }
        (SpellId::Rally, Shape::Circle { radius }) => {
            // The call opens, and lances rise in ranks as it passes.
            stage.wave(Look::Rage, target, radius);
            for rank in 1..=2 {
                let count = rank * 6;
                for i in 0..count {
                    let way = Vec2::from_angle(TAU * i as f32 / count as f32);
                    let foot = area.origin + way * radius * rank as f32 * 0.4;
                    let foot = stage.map.to_screen(foot);
                    for part in 0..4 {
                        stage.spawn(Particle {
                            at: foot + Vec2::Y * (part * 5) as f32,
                            velocity: Vec2::Y * 28.0,
                            pull: 0.0,
                            age: -0.12 * rank as f32,
                            life: 0.5,
                            frames: &frames::SPARKS[Look::Light as usize],
                        });
                    }
                }
            }
        }
        (SpellId::Lodestone, Shape::Circle { radius }) => {
            // Filings come in along the lines of a magnet, above and below.
            const TIME: f32 = 0.38;
            const BEND: f32 = 420.0;
            let end = target + chest;
            for i in 0..36 {
                let way = Vec2::from_angle(TAU * i as f32 / 36.0);
                let reach = radius * if i % 3 == 0 { 0.6 } else { 1.0 };
                let start = stage.map.to_screen(area.origin + way * reach);
                let pull = if i % 2 == 0 { BEND } else { -BEND };
                stage.spawn(Particle {
                    at: start,
                    velocity: (end - start) / TIME - Vec2::Y * pull * TIME / 2.0,
                    pull,
                    age: 0.0,
                    life: TIME,
                    frames: &frames::SPARKS[Look::Slash as usize][..2],
                });
            }
            stage.hit(Look::Rage, end, TIME);
        }
        (SpellId::PlateBurst, Shape::Circle { radius }) => {
            stage.wave(Look::Stone, target, radius);
            stage.hit(Look::Fire, target + chest, 0.0);
            // The plates fly off in an arc and ring on the ground at the rim.
            const TIME: f32 = 0.36;
            const FALL: f32 = -620.0;
            let start = target + chest;
            for i in 0..12 {
                let way = Vec2::from_angle(TAU * i as f32 / 12.0);
                let rim = stage.map.to_screen(area.origin + way * radius);
                stage.spawn(Particle {
                    at: start,
                    velocity: (rim - start) / TIME - Vec2::Y * FALL * TIME / 2.0,
                    pull: FALL,
                    age: 0.0,
                    life: TIME,
                    frames: &frames::LINK[0],
                });
                stage.hit(Look::Slash, rim, TIME);
            }
        }
        (SpellId::Bulwark, _) => {
            // A thread to the ally, then the outline of a large shield before it.
            let way = target - source;
            for i in 0..8 {
                let start = source + chest + way * (i as f32 / 8.0);
                stage.emit(Look::Slash, start, way * 0.4, 0.0, 0.25);
            }
            const HALF: [(f32, f32); 7] = [
                (0.0, 32.0),
                (5.0, 30.0),
                (10.0, 30.0),
                (11.0, 23.0),
                (10.0, 16.0),
                (6.0, 9.0),
                (0.0, 4.0),
            ];
            for (index, (x, y)) in HALF.into_iter().enumerate() {
                for side in [-1.0, 1.0] {
                    stage.spawn(Particle {
                        at: target + Vec2::new(x * side, y),
                        velocity: Vec2::ZERO,
                        pull: 0.0,
                        age: -0.03 * index as f32,
                        life: 0.6,
                        frames: &frames::SPARKS[Look::Slash as usize][..2],
                    });
                }
            }
            stage.hit(Look::Light, target + Vec2::Y * 20.0, 0.2);
        }
        (SpellId::QuakeLeap, Shape::Circle { radius }) => {
            stage.wave(Look::Stone, target, radius);
            stage.hit(Look::Stone, target, 0.0);
            // Rubble jumps straight up where the cracks pass.
            for i in 0..10 {
                let way = Vec2::from_angle(TAU * i as f32 / 10.0);
                for ring in 1..=2 {
                    let spot = area.origin + way * radius * ring as f32 * 0.5;
                    let at = stage.map.to_screen(spot);
                    stage.spawn(Particle {
                        at,
                        velocity: Vec2::Y * (150.0 - 35.0 * ring as f32),
                        pull: -520.0,
                        age: -0.05 * ring as f32,
                        life: 0.42,
                        frames: &frames::SPARKS[Look::Stone as usize][..2],
                    });
                    stage.play(&frames::DUST[0], at, LAYER_EFFECT, 0.4, 0.05 * ring as f32);
                }
            }
        }
        (SpellId::Furrow, _) => {
            // The groove itself is a live picture: here only loose earth.
            for _ in 0..5 {
                let point = stage.point_in(area);
                let at = stage.map.to_screen(point);
                stage.play(&frames::DUST[0], at, LAYER_EFFECT, 0.45, 0.0);
            }
        }
        (SpellId::Planted, _) => {
            stage.wave(Look::Stone, target, 1.2);
            stage.burst(Look::Stone, target, 6, 55.0);
        }
        _ => return false,
    }
    true
}

/// What stays on the screen as long as the spell.
pub(super) fn lasting(map: &Map, pictures: &mut Vec<Picture>, active: &ActiveSpell, caster: Vec2) {
    match active.spell {
        SpellId::Furrow => furrow(map, pictures, active),
        SpellId::Planted => rampart(map, pictures, active.elapsed, caster),
        _ => {}
    }
}

/// Clods along both sides of a groove, which opens from the feet of the caster
/// and closes at the end.
fn furrow(map: &Map, pictures: &mut Vec<Picture>, active: &ActiveSpell) {
    const CLODS: usize = 18;
    /// Seconds to dig it all, and to close it.
    const DIG: f32 = 0.3;
    const CLOSE: f32 = 0.4;
    let def = active.spell.runic_def(active.rune);
    let Shape::Line { length, width } = def.steps[0].shape else {
        return;
    };
    let time = active.elapsed;
    let dug = (time / DIG).min(1.0);
    let size = ((def.duration() - time) / CLOSE).clamp(0.0, 1.0);
    let way = active.aim.direction;
    let layer = LAYER_GROUND_SIGNAL + 1.0;
    let clods = &frames::SPARKS[Look::Stone as usize];
    for i in 0..CLODS {
        let part = i as f32 / (CLODS - 1) as f32;
        if part > dug {
            break;
        }
        let middle = active.aim.origin + way * length * part;
        for side in [-1.0, 1.0] {
            // Uneven, but always in the same place.
            let shake = (i as f32 * 2.4 + side).sin() * 0.12;
            let across = way.perp() * side * (width / 2.0 + shake);
            let clod = &clods[i % 2];
            let scale = (1.3 + shake * 2.0) * size;
            let edge = map.to_screen(middle + across);
            pictures.push(Picture::new(clod, edge, layer + 1.0, scale));
            // Crumbs roll down the inner side.
            let slope = map.to_screen(middle + across * 0.6);
            pictures.push(Picture::new(&clods[2], slope, layer, size));
        }
    }
}

/// Stones around the feet, one row higher at each beat.
fn rampart(map: &Map, pictures: &mut Vec<Picture>, time: f32, caster: Vec2) {
    const POSTS: usize = 10;
    const RADIUS: f32 = 0.75;
    let steps = SpellId::Planted.def().steps;
    for (row, step) in steps.iter().enumerate() {
        let age = time - step.at;
        if age < 0.0 {
            break;
        }
        // Each row comes out of the ground and settles on the one below.
        let rise = (age / 0.15).min(1.0);
        for i in 0..POSTS {
            let turn = (i as f32 + row as f32 * 0.5) / POSTS as f32 * TAU;
            let place = caster + Vec2::from_angle(turn) * RADIUS;
            let height = row as f32 * 5.0 * rise + 2.0;
            let at = map.to_screen(place) + Vec2::Y * height;
            let stone = &frames::SPARKS[Look::Stone as usize][0];
            // The stones behind the caster stay behind.
            let layer = map.depth(place) + row as f32 * 0.001;
            pictures.push(Picture::new(stone, at, layer, 0.6 + 0.4 * rise));
        }
    }
}
