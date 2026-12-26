//! Ice breaks into facets; the two blessings travel in opposite directions.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{FALL_HEIGHT, FLIGHT_HEIGHT, live::Picture, stage::Stage};
use crate::{
    combat::{
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::frames,
    world::{grid::Map, iso::LAYER_EFFECT},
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

pub(super) fn step(stage: &mut Stage, spell: SpellId, area: &Area, target: Vec2) -> bool {
    match (spell, area.shape) {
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
            let heart = target + Vec2::Y * FLIGHT_HEIGHT;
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
