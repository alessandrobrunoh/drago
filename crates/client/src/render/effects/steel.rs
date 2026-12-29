//! The cuts and the guard of the wooden sword.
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
        _ => return false,
    }
    true
}
