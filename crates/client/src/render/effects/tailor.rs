//! Spells of cloth and leather: threads, stitches, smoke and light feet.
use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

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

/// Height of the head of a character, in art pixels.
const HEAD: f32 = 34.0;
/// Turn between one thing and the next, so that they never line up.
const SCATTER: f32 = 2.4;

/// One step of a spell. False leaves it to the common pictures.
pub(super) fn show(
    stage: &mut Stage,
    spell: SpellId,
    area: &Area,
    source: Vec2,
    target: Vec2,
) -> bool {
    let chest = target + Vec2::Y * FLIGHT_HEIGHT;
    match (spell, area.shape) {
        (SpellId::KindledMind, _) => {
            // Sparks climb to the head, where a flame takes.
            let head = target + Vec2::Y * (HEAD + 8.0);
            for i in 0..12 {
                let edge = Vec2::from_angle(TAU * i as f32 / 12.0) * Vec2::new(20.0, 10.0);
                let start = target + edge;
                stage.emit(Look::Light, start, (head - start) / 0.4, 0.0, 0.4);
            }
            stage.play(&frames::FLAMES[0], head, LAYER_EFFECT + 1.0, 0.8, 0.3);
            stage.hit(Look::Light, head, 0.4);
        }
        (SpellId::LifeThread, Shape::Circle { radius }) => {
            // Six waving threads leave the hands of the caster.
            for thread in 0..6 {
                let way = Vec2::from_angle(TAU * thread as f32 / 6.0);
                for i in 1..=12 {
                    let part = i as f32 / 12.0;
                    let wave = way.perp() * (part * TAU).sin() * 0.5;
                    let place = area.origin + way * radius * part + wave;
                    let at = stage.map.to_screen(place) + Vec2::Y * FLIGHT_HEIGHT;
                    let bead = &frames::SPARKS[Look::Light as usize][1..];
                    stage.play(bead, at, LAYER_EFFECT, 0.45, part * 0.3);
                }
            }
            stage.play(&frames::PILLAR[0], target, LAYER_EFFECT, 0.5, 0.0);
        }
        (SpellId::Quarry, _) => {
            // Four corners close on the prey.
            for (x, y) in [(-1.0, -1.0), (-1.0, 1.0), (1.0, -1.0), (1.0, 1.0)] {
                let corner = Vec2::new(x, y);
                for arm in [
                    Vec2::ZERO,
                    Vec2::new(-x * 5.0, 0.0),
                    Vec2::new(0.0, -y * 5.0),
                ] {
                    let travel = corner * 22.0;
                    let end = chest + corner * Vec2::new(12.0, 14.0) + arm;
                    stage.emit(Look::Rage, end + travel, -travel / 0.3, 0.0, 0.3);
                }
            }
            stage.hit(Look::Rage, chest, 0.35);
        }
        (SpellId::ColdBlood, _) => {
            // The cold runs down from the head to the feet.
            for i in 0..14 {
                let x = (i as f32 - 6.5) * 2.0;
                let start = target + Vec2::new(x, HEAD + (i % 3) as f32 * 5.0);
                stage.emit(Look::Frost, start, Vec2::NEG_Y * 60.0, 0.0, 0.6);
            }
            stage.hit(Look::Frost, chest, 0.0);
            stage.wave(Look::Frost, target, 1.2);
        }
        (SpellId::Whistle, _) => {
            // Three notes hop from the mouth to the friend.
            let mouth = source + Vec2::Y * HEAD;
            let end = target + Vec2::Y * HEAD;
            for i in 0..12 {
                let part = i as f32 / 11.0;
                let hop = Vec2::Y * 10.0 * (part * 3.0 * PI).sin().abs();
                let note = &frames::SPARKS[Look::Light as usize][..3];
                let at = mouth.lerp(end, part) + hop;
                stage.play(note, at, LAYER_EFFECT + 1.0, 0.3, part * 0.25);
            }
            stage.wave(Look::Light, target, 1.4);
        }
        (SpellId::Chrysalis, _) => stage.rise(Look::Light, target, 3),
        (SpellId::RuneLining, _) => stage.rise(Look::Frost, target, 5),
        (SpellId::PatchUp, _) => {
            // Two rows of stitches cross over the wound.
            for side in [-1.0, 1.0] {
                for i in 0..6 {
                    let along = i as f32 * 4.0 - 10.0;
                    let at = chest + Vec2::new(along * side, along);
                    let wait = i as f32 * 0.05 + if side > 0.0 { 0.3 } else { 0.0 };
                    let stitch = &frames::SPARKS[Look::Leaf as usize][..2];
                    stage.play(stitch, at, LAYER_EFFECT + 1.0, 0.45, wait);
                }
            }
            stage.rise(Look::Light, target, 6);
        }
        (SpellId::Caltrops, _) => {
            // A glint on some of the nails.
            for _ in 0..4 {
                let point = stage.point_in(area);
                let at = stage.map.to_screen(point) + Vec2::Y * 3.0;
                stage.emit(Look::Slash, at, Vec2::Y * 12.0, 0.0, 0.25);
            }
        }
        (SpellId::Gust, Shape::Circle { radius }) => {
            stage.wave(Look::Frost, target, radius);
            // The dust turns while it runs away.
            for i in 0..36 {
                let way = Vec2::from_angle(TAU * i as f32 / 36.0);
                let life = stage.between(0.3, 0.45);
                let start = stage.map.to_screen(area.origin + way * 0.5) + Vec2::Y * 5.0;
                let end = area.origin + (way + way.perp() * 0.35) * radius;
                let end = stage.map.to_screen(end) + Vec2::Y * 5.0;
                let frames: &[Frame] = if i % 3 == 0 {
                    &frames::SPARKS[Look::Frost as usize]
                } else {
                    &frames::DUST[0]
                };
                stage.spawn(Particle {
                    at: start,
                    velocity: (end - start) / life,
                    pull: 0.0,
                    age: 0.0,
                    life,
                    frames,
                });
            }
        }
        (SpellId::DewTrail, _) => {
            // The drops wet the ground.
            for _ in 0..5 {
                let point = stage.point_in(area);
                let at = stage.map.to_screen(point);
                stage.emit(Look::Frost, at, Vec2::Y * 14.0, -40.0, 0.35);
            }
        }
        (SpellId::StaticSteps, _) => stage.burst(Look::Light, target, 6, 75.0),
        (SpellId::Trip, _) => {
            // A low sweep, and the dust of who stumbles.
            let across = (target - source).normalize_or(Vec2::X).perp();
            for i in -4..=4 {
                let at = target + across * i as f32 * 4.0 + Vec2::Y * 3.0;
                let sweep = &frames::SPARKS[Look::Slash as usize];
                let wait = (i + 4) as f32 * 0.02;
                stage.play(sweep, at, LAYER_EFFECT + 1.0, 0.25, wait);
            }
            stage.hit(Look::Slash, target + Vec2::Y * 4.0, 0.1);
            for side in [-1.0, 1.0] {
                stage.spawn(Particle {
                    at: target,
                    velocity: Vec2::new(side * 35.0, 8.0),
                    pull: 0.0,
                    age: -0.1,
                    life: 0.4,
                    frames: &frames::DUST[0],
                });
            }
        }
        (SpellId::OnTheTrail, _) => {
            // Prints run ahead, left and right.
            for i in 0..8 {
                let side = if i % 2 == 0 { 0.22 } else { -0.22 };
                let place = area.origin
                    + area.direction * (0.6 + i as f32 * 0.5)
                    + area.direction.perp() * side;
                let at = stage.map.to_screen(place);
                let wait = i as f32 * 0.06;
                let print = &frames::SPARKS[Look::Rage as usize][..3];
                stage.play(print, at, LAYER_GROUND_SIGNAL + 2.0, 0.6, wait);
                stage.play(&frames::DUST[0], at, LAYER_GROUND_SIGNAL + 1.0, 0.45, wait);
            }
            stage.wave(Look::Rage, target, 1.2);
        }
        // The smoke is always there: see `lasting`.
        (SpellId::SmokeScreen, _) => {}
        _ => return false,
    }
    true
}

/// What stays on the screen as long as the spell.
pub(super) fn lasting(map: &Map, pictures: &mut Vec<Picture>, active: &ActiveSpell, caster: Vec2) {
    let time = active.elapsed;
    let feet = map.to_screen(caster);
    let radius = match active
        .spell
        .runic_def(active.rune)
        .steps
        .first()
        .map(|step| step.shape)
    {
        Some(Shape::Circle { radius }) => radius,
        _ => 0.0,
    };
    match active.spell {
        SpellId::Chrysalis => {
            // A green thread winds up around the body, thick in the middle.
            let thread = &frames::SPARKS[Look::Leaf as usize];
            let closed = (time * 5.0).clamp(0.3, 1.0);
            for i in 0..44 {
                let part = i as f32 / 43.0;
                if part > closed {
                    break;
                }
                let turn = i as f32 * 0.8 + time * 1.5;
                let width = 3.0 + 11.0 * (part * PI).sin();
                let offset = Vec2::new(turn.cos() * width, part * 40.0 + turn.sin() * 2.0);
                let frame = &thread[usize::from(turn.sin() > 0.0)];
                pictures.push(Picture::new(frame, feet + offset, LAYER_EFFECT, 1.0));
            }
        }
        SpellId::RuneLining => {
            // Six runes, of two strokes each, go around the chest.
            let strokes = &frames::SPARKS[Look::Dark as usize];
            for i in 0..6 {
                let turn = TAU * i as f32 / 6.0 + time * 2.0;
                let at = feet + Vec2::new(turn.cos() * 17.0, FLIGHT_HEIGHT + turn.sin() * 6.0);
                let top = &frames::SPARKS[Look::Frost as usize][1];
                pictures.push(Picture::new(&strokes[0], at, LAYER_EFFECT, 1.0));
                pictures.push(Picture::new(
                    top,
                    at + Vec2::Y * 6.0,
                    LAYER_EFFECT + 1.0,
                    1.0,
                ));
            }
        }
        SpellId::Caltrops => {
            let iron = &frames::SPARKS[Look::Stone as usize][0];
            let edge = &frames::SPARKS[Look::Slash as usize][2];
            let layer = LAYER_GROUND_SIGNAL + 1.0;
            for (_, place) in scattered(active.aim.point, radius, 26) {
                let at = map.to_screen(place);
                pictures.push(Picture::new(iron, at, layer, 0.8));
                pictures.push(Picture::new(edge, at + Vec2::Y * 2.0, layer + 1.0, 1.0));
            }
        }
        SpellId::SmokeScreen => {
            // Each puff grows, thins out and starts again somewhere else.
            for (i, place) in scattered(caster, radius, 34) {
                let part = (time * 0.7 + i as f32 * 0.37).fract();
                let at = map.to_screen(place) + Vec2::Y * (4.0 + 16.0 * part);
                let frame = &frames::DUST[0][1 + (part * 4.0) as usize];
                pictures.push(Picture::new(frame, at, LAYER_EFFECT, 1.5 + part));
            }
        }
        SpellId::DewTrail => {
            // Drops fall all around, each one on its own spot.
            for (i, place) in scattered(caster, radius, 16) {
                let part = (time * 1.5 + i as f32 * 0.29).fract();
                let at = map.to_screen(place) + Vec2::Y * 30.0 * (1.0 - part * part);
                let frame = &frames::SPARKS[Look::Frost as usize][1 + i % 2];
                pictures.push(Picture::new(frame, at, LAYER_EFFECT, 1.0));
            }
        }
        SpellId::StaticSteps => {
            // Short bolts jump out of the feet and change many times a second.
            let beat = (time * 12.0) as usize;
            for bolt in 0..5 {
                let way = Vec2::from_angle((beat * 5 + bolt * 3) as f32 * SCATTER);
                for i in 1..=5 {
                    let bend = if (i + bolt) % 2 == 0 { 0.16 } else { -0.16 };
                    let along = way * radius * i as f32 / 5.0;
                    let at = feet + to_screen(along + way.perp() * bend) + Vec2::Y * 3.0;
                    let frame = &frames::SPARKS[Look::Light as usize][usize::from(i > 2)];
                    pictures.push(Picture::new(frame, at, LAYER_EFFECT, 1.0));
                }
            }
        }
        SpellId::WindWall => {
            let step = &active.spell.def().steps[0];
            let Shape::Wall { length, .. } = step.shape else {
                return;
            };
            let way = active.aim.direction;
            let middle = active.aim.origin + way * step.aim_offset;
            // Gusts climb along the wall, each one in its own time.
            for i in 0..40 {
                let along = (i as f32 * 0.618).fract();
                let part = (time * 1.6 + i as f32 * 0.37).fract();
                let bend = (part * TAU + i as f32).sin() * 0.15;
                let place = middle + way.perp() * length * (along - 0.5) + way * bend;
                let at = map.to_screen(place) + Vec2::Y * (2.0 + 32.0 * part);
                let frame = if i % 3 == 0 {
                    &frames::DUST[0][1 + (part * 4.0) as usize]
                } else {
                    &frames::SPARKS[Look::Frost as usize][i % 3]
                };
                pictures.push(Picture::new(frame, at, LAYER_EFFECT, 1.0 + part * 0.4));
            }
        }
        _ => {}
    }
}

/// Points that fill a circle evenly, always the same, with their number.
fn scattered(center: Vec2, radius: f32, count: usize) -> impl Iterator<Item = (usize, Vec2)> {
    (0..count).map(move |i| {
        let away = radius * ((i as f32 + 0.5) / count as f32).sqrt();
        (i, center + Vec2::from_angle(i as f32 * SCATTER) * away)
    })
}
