//! Shadow closes in; nature grows out from the ground.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{FLIGHT_HEIGHT, live::Picture, stage::Stage};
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
        let Shape::Circle { radius } = active.spell.def().steps[1].shape else {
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
        _ => return false,
    }
    true
}
