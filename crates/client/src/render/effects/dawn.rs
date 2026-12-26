//! Ice breaks into facets; the two blessings travel in opposite directions.

use std::f32::consts::{PI, TAU};

use bevy::prelude::*;

use super::{FALL_HEIGHT, FLIGHT_HEIGHT, live::Picture, stage::Stage};
use crate::{
    combat::{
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

pub(super) fn breath(
    map: &Map,
    pictures: &mut Vec<Picture>,
    caster: Vec2,
    direction: Vec2,
    time: f32,
    length: f32,
    angle: f32,
) {
    // Three advancing ribs, each bowing down to the ground.
    for row in 0..3 {
        let part = (time * 2.0 + row as f32 / 3.0).fract();
        for i in -4..=4 {
            let turn = i as f32 * angle.to_radians() / 8.0;
            let way = Vec2::from_angle(turn).rotate(direction);
            let at = map.to_screen(caster + way * length * part);
            let frame = &frames::SPARKS[Look::Frost as usize][(part * 3.0) as usize];
            let height = FLIGHT_HEIGHT * (1.0 - part * part);
            pictures.push(Picture::new(
                frame,
                at + Vec2::Y * height,
                LAYER_EFFECT,
                1.4,
            ));
        }
    }
}

pub(super) fn fall(pictures: &mut Vec<Picture>, target: Vec2, remaining: f32) {
    // A downward point with a broad, split crown.
    let tip = target + Vec2::Y * FALL_HEIGHT * remaining.max(0.0);
    let spark = &frames::SPARKS[Look::Frost as usize][0];
    for i in 0..5 {
        let at = tip + Vec2::Y * (i as f32 * 6.0);
        pictures.push(Picture::new(spark, at, LAYER_EFFECT, 0.8 + i as f32 * 0.4));
    }
    for side in [-1.0, 1.0] {
        let at = tip + Vec2::new(side * 7.0, 30.0);
        pictures.push(Picture::new(spark, at, LAYER_EFFECT, 1.6));
    }
}

/// Loose crystals roll around the body, so it looks round and packed.
pub(super) fn ball(pictures: &mut Vec<Picture>, head: &Picture, elapsed: f32) {
    let at = head.transform.translation.truncate();
    let crystals = &frames::SPARKS[Look::Frost as usize];
    for i in 0..8 {
        let turn = TAU * i as f32 / 8.0 - elapsed * 12.0;
        let edge = at + Vec2::from_angle(turn) * 4.0;
        pictures.push(Picture::new(&crystals[1], edge, LAYER_EFFECT + 1.0, 1.0));
    }
}

/// Flakes that come down slowly, each on its own place, over a white rim.
pub(super) fn snow(map: &Map, pictures: &mut Vec<Picture>, center: Vec2, radius: f32, time: f32) {
    /// Pixels from which a flake appears.
    const SKY: f32 = 70.0;
    let flakes = &frames::SPARKS[Look::Frost as usize];
    for i in 0..48 {
        let spread = ((i as f32 + 0.5) / 48.0).sqrt() * radius;
        let place = center + Vec2::from_angle(i as f32 * 2.4) * spread;
        let part = (time * 0.7 + i as f32 * 0.37).fract();
        let sway = Vec2::X * (time * 3.0 + i as f32).sin() * 3.0;
        let at = map.to_screen(place) + sway + Vec2::Y * SKY * (1.0 - part);
        pictures.push(Picture::new(&flakes[i % 3], at, LAYER_EFFECT, 1.0));
    }
    for i in 0..28 {
        let edge = Vec2::from_angle(TAU * i as f32 / 28.0) * radius;
        let at = map.to_screen(center + edge);
        let size = 1.0 + 0.3 * (time * 4.0 + i as f32).sin();
        pictures.push(Picture::new(
            &flakes[1],
            at,
            LAYER_GROUND_SIGNAL + 1.0,
            size,
        ));
    }
}

pub(super) fn step(stage: &mut Stage, spell: SpellId, area: &Area, target: Vec2) -> bool {
    let heart = target + Vec2::Y * FLIGHT_HEIGHT;
    match (spell, area.shape) {
        (SpellId::IceCocoon, Shape::Unit) => {
            // Facets come from all around and stop on the shape of an egg.
            for i in 0..18 {
                let way = Vec2::from_angle(TAU * i as f32 / 18.0);
                let shell = heart + way * Vec2::new(12.0, 19.0);
                stage.emit(Look::Frost, shell + way * 22.0, -way * 55.0, 0.0, 0.4);
                stage.play(
                    &frames::SPARKS[Look::Frost as usize],
                    shell,
                    LAYER_EFFECT + 1.0,
                    0.9,
                    0.3 + i as f32 * 0.01,
                );
            }
            stage.hit(Look::Frost, heart, 0.35);
        }
        (SpellId::Shatter, Shape::Unit) => {
            // A cross of cracks, then the pieces fall.
            for i in 0..4 {
                let way = Vec2::from_angle(TAU * (i as f32 + 0.5) / 4.0);
                for j in 0..3 {
                    let at = heart + way * j as f32 * 7.0;
                    stage.hit(Look::Frost, at, j as f32 * 0.04);
                }
            }
            stage.burst(Look::Frost, heart, 22, 130.0);
        }
        // The flakes are already there: a beat only makes the ground glitter.
        (SpellId::Snowfall, _) => {
            for _ in 0..8 {
                let point = stage.point_in(area);
                let at = stage.map.to_screen(point);
                stage.emit(Look::Frost, at, Vec2::Y * 12.0, 0.0, 0.4);
            }
        }
        (SpellId::Ray, Shape::Line { length, .. }) => {
            // A solid beam, lit from the hand to the far end.
            for i in 1..=28 {
                let part = i as f32 / 28.0;
                let place = area.origin + area.direction * length * part;
                let at = stage.map.to_screen(place) + Vec2::Y * FLIGHT_HEIGHT;
                stage.play(&frames::ORBS[0], at, LAYER_EFFECT, 0.24, part * 0.08);
                if i % 4 == 0 {
                    stage.emit(Look::Light, at, Vec2::Y * 22.0, 0.0, 0.45);
                }
            }
            let end = stage.map.to_screen(area.origin + area.direction * length);
            stage.hit(Look::Light, end + Vec2::Y * FLIGHT_HEIGHT, 0.08);
        }
        (SpellId::LightChain, Shape::Unit) => {
            // Links of light leave on both sides, towards whoever is near.
            stage.play(&frames::PILLAR[0], target, LAYER_EFFECT, 0.5, 0.0);
            for side in [-1.0, 1.0] {
                for i in 1..=6 {
                    let part = i as f32 / 6.0;
                    let arc = Vec2::new(side * part * 46.0, 24.0 * (part * PI).sin());
                    let delay = 0.1 + part * 0.2;
                    stage.play(&frames::ORBS[0], heart + arc, LAYER_EFFECT, 0.3, delay);
                }
            }
        }
        (SpellId::Dazzle, Shape::Cone { length, angle }) => {
            // Straight rays that leave together, from one white flash.
            let source = stage.map.to_screen(area.origin) + Vec2::Y * FLIGHT_HEIGHT;
            for i in -4..=4 {
                let turn = i as f32 * angle.to_radians() / 8.0;
                let way = Vec2::from_angle(turn).rotate(area.direction);
                let end = stage.map.to_screen(area.origin + way * length);
                for j in 1..=5 {
                    let at = source.lerp(end + Vec2::Y * FLIGHT_HEIGHT, j as f32 / 5.0);
                    stage.play(
                        &frames::SPARKS[Look::Light as usize],
                        at,
                        LAYER_EFFECT,
                        0.45,
                        j as f32 * 0.02,
                    );
                }
            }
            for i in 0..3 {
                stage.hit(Look::Light, source, i as f32 * 0.06);
            }
        }
        (SpellId::Penance, Shape::Unit) => {
            // The weight comes down on the enemy, and what is left goes up.
            for i in 0..8 {
                let at = heart + Vec2::Y * (60.0 + i as f32 * 5.0);
                stage.emit(Look::Light, at, Vec2::NEG_Y * 230.0, 0.0, 0.28);
            }
            stage.play(&frames::PILLAR[0], target, LAYER_EFFECT, 0.4, 0.22);
            stage.hit(Look::Light, heart, 0.25);
            stage.rise(Look::Light, target, 8);
        }
        (SpellId::Avalanche, Shape::Line { length, width }) => {
            // The middle of each bank overtakes its wings.
            for bank in 1..=8 {
                for lane in -2..=2 {
                    let side = lane as f32 * 0.5;
                    let place = area.origin
                        + area.direction * (length * bank as f32 / 8.0)
                        + area.direction.perp() * (width * side * 0.5);
                    let at = stage.map.to_screen(place);
                    stage.hit(Look::Frost, at, bank as f32 * 0.035 + side.abs() * 0.06);
                }
            }
        }
        (SpellId::Spire, Shape::Circle { radius }) => {
            stage.wave(Look::Frost, target, radius);
            for height in 0..5 {
                let at = target + Vec2::Y * (height as f32 * 9.0);
                stage.hit(Look::Frost, at, height as f32 * 0.035);
            }
            stage.burst(Look::Frost, target, 16, 95.0);
        }
        (SpellId::Reflection, Shape::Circle { radius }) => {
            // Opposing facets rebound to meet above the caster.
            stage.wave(Look::Frost, target, radius);
            for i in 0..12 {
                let ray = Vec2::from_angle(i as f32 * TAU / 12.0);
                let edge = stage.map.to_screen(area.origin + ray * radius);
                stage.hit(Look::Frost, edge, 0.18);
                let velocity = (target + Vec2::Y * 32.0 - edge) / 0.5;
                stage.emit(Look::Frost, edge, velocity, 0.0, 0.5);
            }
            stage.hit(Look::Frost, target + Vec2::Y * 32.0, 0.5);
        }
        (SpellId::FirstSong, Shape::Circle { radius }) => {
            stage.wave(Look::Light, target, radius);
            for i in 0..8 {
                let ray = Vec2::from_angle(i as f32 * TAU / 8.0);
                let at = stage.map.to_screen(area.origin + ray * radius);
                stage.play(&frames::PILLAR[0], at, LAYER_EFFECT, 0.35, 0.04 * i as f32);
            }
        }
        (SpellId::Vow, Shape::Unit) => {
            // Two halves of a seal close from above and below.
            for side in [-1.0, 1.0] {
                for i in -4..=4 {
                    let x = i as f32 * 3.0;
                    let offset = Vec2::new(x, side * (14.0 - x.abs()));
                    let travel = Vec2::Y * side * 18.0;
                    stage.emit(
                        Look::Light,
                        heart + offset + travel,
                        -travel / 0.3,
                        0.0,
                        0.3,
                    );
                }
            }
            stage.play(&frames::PILLAR[0], target, LAYER_EFFECT, 0.55, 0.25);
            stage.hit(Look::Light, heart, 0.3);
        }
        _ => return false,
    }
    true
}
