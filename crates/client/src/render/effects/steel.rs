//! Each cut or revolution is driven by its own step, even during a channel.
use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    FLIGHT_HEIGHT, Particle,
    stage::{Stage, swing},
};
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
        (SpellId::Riposte, Shape::Cone { length, angle }) => {
            // The cut goes out, and its light comes back to who gave it.
            let center = stage.map.to_screen(area.origin);
            stage.play(swing(spell, way), center, LAYER_EFFECT, 0.2, 0.0);
            let chest = center + Vec2::Y * FLIGHT_HEIGHT;
            for i in 0..=10 {
                let turn = (i as f32 / 10.0 - 0.5) * angle.to_radians();
                let ray = Vec2::from_angle(turn).rotate(way) * length;
                let edge = stage.map.to_screen(area.origin + ray);
                stage.spawn(Particle {
                    at: edge,
                    velocity: (chest - edge) / 0.25,
                    pull: 0.0,
                    age: -0.12,
                    life: 0.25,
                    frames: &frames::SPARKS[Look::Light as usize],
                });
            }
        }
        (SpellId::Onslaught, Shape::Contact) => {
            // The track of the run, then a red gash across who stopped it.
            for i in 0..=10 {
                let t = i as f32 / 10.0;
                let at = stage.map.to_screen(area.origin - way * (3.0 * t));
                let at = at + Vec2::Y * (FLIGHT_HEIGHT * 0.7);
                stage.play(&frames::SPARKS[0], at, LAYER_EFFECT, 0.3 - 0.15 * t, 0.0);
            }
            let chest = stage.map.to_screen(area.origin) + Vec2::Y * FLIGHT_HEIGHT;
            stage.hit(Look::Slash, chest, 0.0);
            for i in -4..=4 {
                let at = chest + Vec2::new(i as f32 * 3.0, i as f32 * 3.5);
                let delay = 0.08 + (i + 4) as f32 * 0.012;
                let gash = &frames::SPARKS[Look::Rage as usize];
                stage.play(gash, at, LAYER_EFFECT + 1.0, 0.35, delay);
            }
        }
        (SpellId::CrossedGuard, Shape::Unit) => {
            // Two blades cross in front of the chest. Then the aura stays.
            let feet = stage.map.to_screen(area.origin);
            for side in [-1.0, 1.0] {
                for i in 0..=8 {
                    let t = i as f32 / 8.0;
                    let at = feet + Vec2::new(side * (14.0 - 28.0 * t), 4.0 + 28.0 * t);
                    stage.play(&frames::SPARKS[0], at, LAYER_EFFECT, 0.6, t * 0.12);
                }
            }
            stage.hit(Look::Light, feet + Vec2::Y * 18.0, 0.12);
            stage.wave(Look::Stone, feet, 1.2);
        }
        (SpellId::Stump, Shape::Circle { radius }) => {
            // The rings of a cut trunk, with the chips that jump off its edge.
            let center = stage.map.to_screen(area.origin);
            for ring in [1.0, 0.7, 0.4] {
                stage.wave(Look::Stone, center, radius * ring);
            }
            for i in 0..14 {
                let ray = Vec2::from_angle(TAU * i as f32 / 14.0) * radius;
                let at = stage.map.to_screen(area.origin + ray);
                stage.play(&frames::DUST[0], at, LAYER_EFFECT, 0.3, 0.0);
                stage.emit(Look::Arrow, at, Vec2::Y * 75.0, -420.0, 0.35);
            }
        }
        (SpellId::Bark, Shape::Unit) => {
            // Plates close around the body from the feet up, over green sap.
            let feet = stage.map.to_screen(area.origin);
            for row in 0..4 {
                let height = row as f32 * 8.0;
                let delay = row as f32 * 0.07;
                for x in [-11.0, 0.0, 11.0] {
                    // The one in front hangs lower, as on a round trunk.
                    let drop = if x == 0.0 { 4.0 } else { 0.0 };
                    let at = feet + Vec2::new(x, height + 2.0 - drop);
                    let plate = &frames::IMPACTS[Look::Arrow as usize][..2];
                    stage.play(plate, at, LAYER_EFFECT, 0.3, delay);
                    let sap = &frames::SPARKS[Look::Leaf as usize];
                    stage.play(sap, at, LAYER_EFFECT + 1.0, 0.4, delay + 0.2);
                }
            }
        }
        (SpellId::LowCut, Shape::Cone { length, angle }) => {
            // A cut at the height of the ankles, and roots that come up after it.
            let center = stage.map.to_screen(area.origin);
            let low = center - Vec2::Y * 6.0;
            stage.play(swing(spell, way), low, LAYER_EFFECT, 0.24, 0.0);
            for i in 0..=12 {
                let t = i as f32 / 12.0;
                let ray = Vec2::from_angle((t - 0.5) * angle.to_radians()).rotate(way);
                let part = if i % 2 == 0 { 0.95 } else { 0.6 };
                let at = stage.map.to_screen(area.origin + ray * (length * part));
                stage.play(&frames::DUST[0], at, LAYER_EFFECT, 0.3, t * 0.12);
                for knot in 0..3 {
                    let knot = knot as f32;
                    let at = at + Vec2::new((knot - 1.0) * 2.0, knot * 4.0);
                    let root = &frames::SPARKS[Look::Leaf as usize];
                    stage.play(root, at, LAYER_EFFECT, 0.6, 0.12 + (t + knot) * 0.06);
                }
            }
        }
        (SpellId::WoodFever, Shape::Unit) => {
            // Two threads climb around the body, one of leaves and one of blood.
            let feet = stage.map.to_screen(area.origin);
            for (look, start) in [(Look::Leaf, 0.0), (Look::Rage, TAU / 2.0)] {
                for i in 0..16 {
                    let t = i as f32 / 16.0;
                    let (sin, cos) = (start + t * TAU * 1.5).sin_cos();
                    let at = feet + Vec2::new(cos * 14.0, t * 34.0 + sin * 5.0);
                    stage.play(
                        &frames::SPARKS[look as usize],
                        at,
                        LAYER_EFFECT,
                        0.45,
                        t * 0.35,
                    );
                }
            }
            stage.hit(Look::Rage, feet + Vec2::Y * 38.0, 0.35);
        }
        _ => return false,
    }
    true
}
