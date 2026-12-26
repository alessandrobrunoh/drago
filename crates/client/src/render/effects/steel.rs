//! Each cut or revolution is driven by its own step, even during a channel.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::stage::{Stage, swing};
use crate::{
    combat::{
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::frames,
    world::iso::LAYER_EFFECT,
};

pub(super) fn show(stage: &mut Stage, spell: SpellId, area: &Area) -> bool {
    let way = area.direction;
    match (spell, area.shape) {
        (SpellId::MoonTide, Shape::Cone { length, angle }) => {
            // A silver crest races from one horn of the crescent to the other.
            let center = stage.map.to_screen(area.origin);
            stage.play(swing(spell, way), center, LAYER_EFFECT, 0.24, 0.0);
            let crest = &frames::SPARKS[Look::Slash as usize];
            for i in 0..=16 {
                let t = i as f32 / 16.0;
                let ray = Vec2::from_angle((t - 0.5) * angle.to_radians()).rotate(way);
                let at = stage.map.to_screen(area.origin + ray * length);
                stage.play(crest, at, LAYER_EFFECT, 0.16, t * 0.14);
            }
        }
        (SpellId::LavaFlow, Shape::Line { length, width }) => {
            // A seam that opens down the middle, then bubbles at alternate banks.
            for i in 0..=20 {
                let t = i as f32 / 20.0;
                let point = area.origin + way * (length * t);
                let side = if i % 2 == 0 { -0.3 } else { 0.3 };
                let bank = stage.map.to_screen(point + way.perp() * (width * side));
                let seam = stage.map.to_screen(point);
                stage.play(&frames::FLAMES[0], seam, LAYER_EFFECT, 0.7, t * 0.22);
                stage.play(
                    &frames::FLAMES[0],
                    bank,
                    LAYER_EFFECT,
                    0.45,
                    t * 0.22 + 0.16,
                );
            }
        }
        (SpellId::Fell, Shape::Line { length, width }) => {
            // A falling trunk leaves paired clouds either side of the split.
            for i in 1..=8 {
                let t = i as f32 / 8.0;
                let point = area.origin + way * (length * t);
                let at = stage.map.to_screen(point);
                stage.hit(Look::Stone, at, t * 0.12);
                for side in [-0.5, 0.5] {
                    let edge = stage.map.to_screen(point + way.perp() * (width * side));
                    stage.play(&frames::DUST[0], edge, LAYER_EFFECT, 0.35, t * 0.12 + 0.06);
                }
            }
        }
        (SpellId::Millstone, Shape::Circle { radius }) => {
            let center = stage.map.to_screen(area.origin);
            stage.play(&frames::WHIRL[0], center, LAYER_EFFECT, 0.5, 0.0);
            // Two grinding teeth trace opposite halves of the rim.
            for i in 0..24 {
                let ray = Vec2::from_angle(TAU * i as f32 / 24.0);
                let at = stage.map.to_screen(area.origin + ray * radius);
                let delay = (i % 12) as f32 * 0.04;
                stage.play(&frames::DUST[0], at, LAYER_EFFECT, 0.18, delay);
            }
        }
        (SpellId::StagRush, Shape::Contact) => {
            // Forked antlers spring forward from the point of contact.
            let target = stage.map.to_screen(area.origin);
            stage.hit(Look::Slash, target + Vec2::Y * 15.0, 0.0);
            for side in [-1.0, 1.0] {
                for i in 0..=8 {
                    let t = i as f32 / 8.0;
                    let horn = way * (t * 2.0) + way.perp() * (side * t.sqrt());
                    let at = stage.map.to_screen(area.origin + horn);
                    stage.play(&frames::DUST[0], at, LAYER_EFFECT, 0.24, t * 0.16);
                    if i == 3 || i == 6 {
                        stage.hit(Look::Slash, at + Vec2::Y * 10.0, t * 0.16);
                    }
                }
            }
        }
        _ => return false,
    }
    true
}
