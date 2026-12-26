//! Shadow closes in; nature grows out from the ground.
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
    render::frames,
    world::{
        grid::Map,
        iso::{LAYER_EFFECT, LAYER_GROUND_SIGNAL, to_screen},
    },
};

/// Keep the body on the collision path. Only the feather tips beat.
pub(super) fn wings(pictures: &mut Vec<Picture>, head: &Picture, active: &ActiveSpell) {
    let at = head.transform.translation.truncate();
    let way = to_screen(active.aim.direction).normalize_or_zero();
    let beat = (active.elapsed * 30.0 + way.to_angle()).sin();
    for side in [-1.0, 1.0] {
        for i in 1..=3 {
            let span = i as f32;
            let tip = at + way.perp() * side * span * 3.0 - way * span * span
                + Vec2::Y * beat * span * 2.0;
            let feather = &frames::SPARKS[Look::Dark as usize][i - 1];
            pictures.push(Picture::new(feather, tip, LAYER_EFFECT, 1.0));
        }
    }
}

pub(super) fn circle(
    map: &Map,
    pictures: &mut Vec<Picture>,
    active: &ActiveSpell,
    caster: Vec2,
    radius: f32,
) {
    let t = active.elapsed;
    if active.spell == SpellId::Swarm {
        for i in 0..24 {
            let phase = i as f32 * 2.4;
            let turn = phase + t * (3.0 + phase.sin());
            let offset = Vec2::from_angle(turn) * radius * (0.7 + 0.25 * phase.cos());
            let at = map.to_screen(caster + offset) + Vec2::Y * (14.0 + 8.0 * (turn * 3.0).sin());
            let bee = &frames::SPARKS[Look::Light as usize][1 + (i + (t * 18.0) as usize) % 2];
            pictures.push(Picture::new(bee, at, LAYER_EFFECT, 1.0));
        }
    } else {
        // Caps sprout along the rim of the impending burst.
        let Shape::Circle { radius } = active.spell.runic_def(active.rune).steps[1].shape else {
            return;
        };
        for i in 0..12 {
            let angle = TAU * i as f32 / 12.0;
            let at = map.to_screen(active.aim.point + Vec2::from_angle(angle) * radius);
            let growth = (t * 4.0 - i as f32 * 0.18).clamp(0.15, 1.0);
            pictures.push(Picture::new(
                // Short and down to the ground. The first two hang in the air.
                &frames::PILLAR[0][4],
                at,
                LAYER_EFFECT,
                growth * 0.2,
            ));
            let cap = at + Vec2::Y * 9.0 * growth;
            let mut top = Picture::new(&frames::ORBS[2][i % 4], cap, LAYER_EFFECT + 1.0, growth);
            top.transform.scale.y *= 0.55;
            pictures.push(top);
        }
    }
}

/// Low clouds that turn slowly and swell, closer together than the bees.
pub(super) fn mist(map: &Map, pictures: &mut Vec<Picture>, center: Vec2, radius: f32, time: f32) {
    // It opens in a moment instead of being there at once.
    let open = (time * 3.0).clamp(0.3, 1.0);
    for i in 0..40 {
        let phase = i as f32 * 2.4;
        let spread = ((i as f32 + 0.5) / 40.0).sqrt() * radius * open;
        let turn = phase + time * 0.5;
        let at = map.to_screen(center + Vec2::from_angle(turn) * spread);
        let height = 6.0 + 4.0 * (time * 1.7 + phase).sin();
        let size = 1.3 + 0.4 * (time * 2.0 + phase).cos();
        let cloud = &frames::ORBS[1][(i + (time * 5.0) as usize) % 4];
        let mut puff = Picture::new(cloud, at + Vec2::Y * height, LAYER_EFFECT, size);
        puff.transform.scale.y *= 0.6;
        pictures.push(puff);
    }
}

/// Tufts that grow from the middle and stay on the ground, under everyone.
pub(super) fn moss(map: &Map, pictures: &mut Vec<Picture>, center: Vec2, radius: f32, time: f32) {
    let tufts = &frames::SPARKS[Look::Leaf as usize];
    for i in 0..90 {
        let part = ((i as f32 + 0.5) / 90.0).sqrt();
        let growth = (time * 4.0 - part * 1.5).clamp(0.2, 1.0);
        let at = map.to_screen(center + Vec2::from_angle(i as f32 * 2.4) * part * radius);
        let mut tuft = Picture::new(&tufts[i % 2], at, LAYER_GROUND_SIGNAL + 1.0, growth * 1.5);
        tuft.transform.scale.y *= 0.6;
        pictures.push(tuft);
    }
}

/// A green spark. The common ones of [`Look::Leaf`] are golden pollen.
fn green(stage: &mut Stage, at: Vec2, velocity: Vec2, pull: f32, life: f32) {
    stage.spawn(Particle {
        at,
        velocity,
        pull,
        age: 0.0,
        life,
        frames: &frames::SPARKS[Look::Leaf as usize],
    });
}

pub(super) fn show(
    stage: &mut Stage,
    spell: SpellId,
    area: &Area,
    source: Vec2,
    target: Vec2,
) -> bool {
    let chest = target + Vec2::Y * FLIGHT_HEIGHT;
    match (spell, area.shape) {
        (SpellId::Eclipse, Shape::Circle { radius }) => {
            // The rim shrinks to the next beat with a golden crescent on one side.
            // Only the last beat closes on the center.
            let steps = spell.def().steps;
            let is_last = steps.last().is_some_and(|step| step.shape == area.shape);
            let stop = if is_last { 0.0 } else { 0.65 };
            for i in 0..32 {
                let edge = Vec2::from_angle(TAU * i as f32 / 32.0) * radius;
                let start = stage.map.to_screen(area.origin + edge);
                let look = if i < 10 { Look::Light } else { Look::Dark };
                let velocity = (target - start) * (1.0 - stop) / 0.6;
                stage.emit(look, start, velocity, 0.0, 0.6);
            }
            if is_last {
                stage.hit(Look::Dark, target, 0.5);
            }
        }
        (SpellId::Hollow, Shape::Circle { radius }) => {
            for i in 0..32 {
                let edge = Vec2::from_angle(TAU * i as f32 / 32.0) * radius;
                let start = stage.map.to_screen(area.origin + edge);
                stage.emit(Look::Dark, start, (target - start) * 2.0, 0.0, 0.5);
            }
            stage.hit(Look::Dark, target, 0.45);
        }
        (SpellId::TornPage, _) => {
            stage.fly(Look::Dark, source, target, f32::INFINITY);
            let delay = super::flight_time(spell, source, target);
            for side in [-1.0, 1.0] {
                for i in 0..6 {
                    let tear = Vec2::new(side * (i * 3) as f32, 12.0 - (i * 4) as f32);
                    stage.play(
                        &frames::SPARKS[0],
                        chest + tear,
                        LAYER_EFFECT,
                        0.4,
                        delay + i as f32 * 0.04,
                    );
                }
            }
        }
        (SpellId::Flock, _) => {
            for side in [-1.0, 1.0] {
                let wing = to_screen(area.direction.perp() * side);
                stage.emit(Look::Dark, chest, wing * 3.0, -160.0, 0.48);
            }
            stage.hit(Look::Dark, chest, 0.0);
        }
        (SpellId::GreatOak, Shape::Circle { radius }) => {
            stage.play(&frames::PILLAR[0], target, LAYER_EFFECT, 0.75, 0.0);
            for i in 0..8 {
                let way = Vec2::from_angle(TAU * i as f32 / 8.0);
                for j in 1..=5 {
                    let root = way * radius * j as f32 / 5.0;
                    let at = stage.map.to_screen(area.origin + root);
                    stage.play(
                        &frames::SPARKS[Look::Stone as usize],
                        at,
                        LAYER_EFFECT,
                        0.55,
                        j as f32 * 0.05,
                    );
                }
                stage.emit(Look::Leaf, target + Vec2::Y * 36.0, way * 65.0, -110.0, 0.7);
            }
        }
        (SpellId::Swarm, _) => stage.rise(Look::Leaf, target, 4),
        (SpellId::FairyRing, Shape::Circle { radius }) => {
            if area.shape == spell.def().steps[0].shape {
                stage.wave(Look::Leaf, target, radius);
            } else {
                for i in 0..12 {
                    let way = Vec2::from_angle(TAU * i as f32 / 12.0);
                    let at = stage.map.to_screen(area.origin + way * radius);
                    stage.burst(Look::Leaf, at, 5, 85.0);
                }
                stage.hit(Look::Leaf, target, 0.0);
            }
        }
        (SpellId::Leech, _) => {
            // Everything goes the wrong way: from the enemy to the caster.
            stage.hit(Look::Dark, chest, 0.0);
            stage.fly(Look::Dark, target, source, f32::INFINITY);
            for _ in 0..7 {
                let life = stage.between(0.3, 0.45);
                stage.emit(Look::Rage, chest, (source - target) / life, 0.0, life);
            }
        }
        (SpellId::BlackMist, _) => stage.rise(Look::Dark, target, 5),
        (SpellId::Theft, _) => {
            // The light of the enemy is torn off and closes around the caster.
            let hands = source + Vec2::Y * FLIGHT_HEIGHT;
            stage.hit(Look::Dark, chest, 0.0);
            stage.fly(Look::Light, target, source, f32::INFINITY);
            for i in 0..14 {
                let way = Vec2::from_angle(TAU * i as f32 / 14.0);
                stage.emit(Look::Light, chest + way * 14.0, -way * 40.0, 0.0, 0.3);
                let shell = hands + way * Vec2::new(13.0, 18.0);
                let sparks = &frames::SPARKS[Look::Dark as usize];
                stage.play(sparks, shell, LAYER_EFFECT + 1.0, 0.6, 0.3);
            }
        }
        (SpellId::ShadeChain, _) => {
            // Drawn again at each beat, so the pull is seen for as long as it lasts.
            let hands = source + Vec2::Y * FLIGHT_HEIGHT;
            let links = (hands.distance(chest) / 9.0).clamp(1.0, 40.0) as usize;
            for i in 0..=links {
                let part = i as f32 / links as f32;
                let sag = Vec2::NEG_Y * 9.0 * (part * PI).sin();
                stage.play(
                    &frames::SPARKS[Look::Dark as usize],
                    hands.lerp(chest, part) + sag,
                    LAYER_EFFECT,
                    0.55,
                    part * 0.12,
                );
            }
            for i in 0..10 {
                let way = Vec2::from_angle(TAU * i as f32 / 10.0) * Vec2::new(1.0, 0.5);
                stage.emit(Look::Dark, target + way * 20.0, -way * 50.0, 0.0, 0.35);
            }
        }
        (SpellId::VineWhip, Shape::Line { length, .. }) => {
            // A wave runs along the vine and cracks at its end.
            for i in 1..=24 {
                let part = i as f32 / 24.0;
                let bend = (part * TAU).sin() * 0.45 * (1.0 - part);
                let place =
                    area.origin + area.direction * length * part + area.direction.perp() * bend;
                let at = stage.map.to_screen(place) + Vec2::Y * FLIGHT_HEIGHT * 0.7;
                stage.play(
                    &frames::SPARKS[Look::Leaf as usize],
                    at,
                    LAYER_EFFECT,
                    0.35,
                    part * 0.1,
                );
            }
            let end = stage.map.to_screen(area.origin + area.direction * length);
            stage.hit(Look::Leaf, end + Vec2::Y * FLIGHT_HEIGHT * 0.7, 0.1);
        }
        (SpellId::LivingSap, _) => {
            // Two threads of sap climb around the body.
            for side in [0.0, PI] {
                for i in 0..12 {
                    let part = i as f32 / 12.0;
                    let x = (part * TAU + side).cos() * 11.0;
                    stage.play(
                        &frames::SPARKS[Look::Leaf as usize],
                        target + Vec2::new(x, part * 36.0),
                        LAYER_EFFECT,
                        0.6,
                        part * 0.35,
                    );
                }
            }
            stage.rise(Look::Leaf, target, 5);
        }
        (SpellId::Dandelion, Shape::Circle { radius }) => {
            // White seeds, each hanging from a green stalk, blown to the rim.
            stage.wave(Look::Leaf, target, radius);
            for i in 0..26 {
                let way = Vec2::from_angle(TAU * i as f32 / 26.0);
                let edge = stage.map.to_screen(area.origin + way * radius);
                let life = stage.between(0.55, 0.85);
                let velocity = (edge - target) / life;
                green(stage, chest, velocity, -12.0, life);
                stage.spawn(Particle {
                    at: chest + Vec2::Y * 5.0,
                    velocity,
                    pull: -12.0,
                    age: 0.0,
                    life,
                    frames: &frames::SPARKS[Look::Slash as usize],
                });
            }
        }
        (SpellId::Moss, _) => {
            for _ in 0..10 {
                let point = stage.point_in(area);
                let at = stage.map.to_screen(point);
                let speed = Vec2::Y * stage.between(10.0, 28.0);
                green(stage, at, speed, 0.0, 0.6);
            }
        }
        _ => return false,
    }
    true
}
