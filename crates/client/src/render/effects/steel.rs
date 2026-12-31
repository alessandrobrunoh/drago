//! The cuts and the guard of the wooden sword.

use bevy::prelude::*;

use super::{
    brush::{Blade, CHEST, level},
    stage::Stage,
    swarm::{Mote, Way},
};
use crate::{
    combat::{
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::scene::effects::{Dab, across, strokes::Stroke, upwards},
};

pub(super) fn show(stage: &mut Stage, spell: SpellId, area: &Area, caster: Entity) -> bool {
    let way = area.direction;
    match (spell, area.shape) {
        (SpellId::Riposte, Shape::Cone { length, angle }) => {
            // The cut goes out, and its light comes back to who gave it.
            let blade = Blade::new(way, length, angle.to_radians());
            stage.cut(Look::Slash, caster, area.origin, blade);
            let chest = stage.chest(area.origin);
            for index in 0..stage.room(9) {
                let turn = (index as f32 / 8.0 - 0.5) * angle.to_radians();
                let ray = Vec2::from_angle(turn).rotate(way) * length;
                let edge = stage.chest(area.origin + ray);
                let mut spark = Mote::new(Stroke::Needle, Look::Light, edge, 0.25);
                spark.velocity = (chest - edge) / 0.25;
                spark.way = Way::Along;
                spark.size = [0.3, 0.12];
                spark.slim = 0.25;
                stage.after(0.14, |stage| stage.add_mote(spark));
            }
        }
        (SpellId::Onslaught, Shape::Contact) => {
            // The track of the run, then a red gash across who stopped it.
            let start = area.origin - way * 3.0;
            stage.act(start, 0.35, move |brush, at, part| {
                for (up, half) in [(0.9, 0.35), (0.45, 0.22)] {
                    let from = brush.stand(at + way * 3.0 * part) + Vec3::Y * up;
                    let to = brush.stand(at + way * 3.0) + Vec3::Y * up;
                    brush.tail(Look::Slash, from, to, half, 1.0 - part);
                }
            });
            let chest = stage.chest(area.origin);
            stage.hit(Look::Slash, chest);
            stage.after(0.06, |stage| {
                gash(stage, area.origin);
                stage.spray(Look::Rage, chest, 9, 5.5);
            });
        }
        (SpellId::CrossedGuard, Shape::Unit) => {
            // Two blades cross in front of the chest. Then the aura stays.
            stage.act_on(caster, area.origin, 0.6, |brush, at, part| {
                let middle = brush.stand(at) + Vec3::Y * CHEST;
                let out = (part * 5.0).min(1.0);
                for side in [-1.0, 1.0] {
                    let ray = (across() * side + upwards() * 0.9) * 0.85;
                    let dab = Dab::new(Stroke::Needle, Look::Slash)
                        .alpha((1.0 - part) * 1.6)
                        .pull(1.0);
                    let from = middle - ray;
                    brush.canvas.streak(dab, from, from + ray * 2.0 * out, 0.15);
                }
            });
            let front = stage.chest(area.origin) + level(way) * 0.4;
            stage.after(0.12, |stage| stage.flash(Look::Light, front, 0.7));
            stage.wave(Look::Stone, area.origin, 1.2);
        }
        _ => return false,
    }
    true
}

/// A wound across somebody, seen for a moment.
pub(super) fn gash(stage: &mut Stage, ground: Vec2) {
    stage.act(ground, 0.32, |brush, at, part| {
        let middle = brush.stand(at) + Vec3::Y * CHEST;
        let ray = (across() + upwards() * 1.1) * 0.75;
        let dab = Dab::new(Stroke::Needle, Look::Rage)
            .alpha((1.0 - part) * 1.5)
            .pull(1.0);
        let out = (part * 6.0).min(1.0);
        brush
            .canvas
            .streak(dab, middle - ray, middle - ray + ray * 2.0 * out, 0.2);
    });
}
