//! What helmet, armour and shoes do. Everybody has the same spells, so each one
//! has to be told from the others at a glance, even in a crowd.

use std::f32::consts::{FRAC_1_SQRT_2, TAU};

use bevy::prelude::*;

use super::{
    brush::{Brush, CHEST, around, chance, level, swell},
    stage::Stage,
};
use crate::{
    combat::{
        cast::{ActiveSpell, step_area},
        definition::{Look, Shape},
        shapes::Area,
        spells::SpellId,
    },
    render::scene::{
        effects::{Dab, forms::Form, strokes::Stroke},
        turned,
    },
};

/// Metres from the ground to the top of the bubble.
const DOME: f32 = 3.2;

/// Whether its pictures are all in [`lasting`], so that its pulses add nothing.
pub(super) fn is_zone(spell: SpellId) -> bool {
    spell == SpellId::Bubble
}

/// One step of a spell. False leaves it to the common pictures.
pub(super) fn show(
    stage: &mut Stage,
    spell: SpellId,
    area: &Area,
    caster: Entity,
    target: Vec2,
) -> bool {
    match (spell, area.shape) {
        (SpellId::VitalShield, _) => {
            stage.wrap(Look::Frost, caster, target);
            shield(stage, target, 1.8);
        }
        (SpellId::Purification, Shape::Circle { radius }) => {
            // The light goes out from the caster and takes everything away.
            stage.wave(Look::Light, area.origin, radius);
            stage.pillar(Look::Light, area.origin, 0.5);
            stage.shower(Look::Light, area.origin, radius * 0.9, 8);
            stage.after(0.12, |stage| {
                stage.wave(Look::Light, area.origin, radius * 0.7);
                stage.rise(Look::Light, area.origin, 4);
            });
        }
        // The picture of who concentrates is a live one.
        (SpellId::Concentration, _) => {}
        (SpellId::Roll, _) => {
            stage.wave(Look::Slash, target, 1.0);
            stage.dust(Look::Stone, target, 0.8, 5);
        }
        (SpellId::Rush, _) => {
            stage.wave(Look::Leaf, target, 1.5);
            stage.dust(Look::Stone, target, 0.9, 5);
            stage.rise(Look::Leaf, target, 4);
        }
        _ => return false,
    }
    true
}

/// A shield that appears before somebody, low enough to leave the face free.
fn shield(stage: &mut Stage, target: Vec2, size: f32) {
    // Always towards the camera: seen from the side it would say nothing.
    let way = Vec2::splat(FRAC_1_SQRT_2);
    stage.act(target, 0.75, move |brush, at, part| {
        let up = swell(part, 0.2, 0.01);
        let gone = ((part - 0.6) / 0.4).max(0.0);
        let at = brush.stand(at + way * 0.8) + Vec3::Y * 0.05;
        let place = Transform::from_translation(at)
            .with_rotation(turned(way.to_angle()) * Quat::from_rotation_x(-0.25))
            .with_scale(Vec3::splat(size * (0.35 + 0.25 * up)));
        brush
            .canvas
            .solid(Form::Shield, Look::Frost, place, 0.3, gone);
    });
    let front = stage.stand(target + way * 0.8) + Vec3::Y;
    stage.after(0.12, |stage| {
        stage.flash(Look::Light, front, 0.75);
        stage.wave(Look::Frost, target, 1.3);
    });
}

/// What stays on the screen as long as the spell. False when it is not one of
/// these.
pub(super) fn lasting(brush: &mut Brush, active: &ActiveSpell, caster: Vec2) -> bool {
    match active.spell {
        SpellId::Bubble => bubble(brush, active, caster),
        SpellId::Concentration => mind(brush, active.elapsed, caster),
        _ => return false,
    }
    true
}

/// A dome seen by its ribs: who is inside has to be seen too.
fn bubble(brush: &mut Brush, active: &ActiveSpell, caster: Vec2) {
    const RIBS: usize = 6;
    const POINTS: usize = 9;
    let def = active.spell.def();
    let area = step_area(def, &def.steps[0], &active.aim, caster, active.aim.point);
    let Shape::Circle { radius } = area.shape else {
        return;
    };
    let (time, center) = (active.elapsed, area.origin);
    let left = ((def.area_duration - time) / 0.4).clamp(0.0, 1.0);
    let grown = (time * 5.0).min(1.0) * left;
    brush.pool(Look::Frost, center, radius, 0.4 * grown);
    let middle = brush.stand(center);
    for (index, way) in around(RIBS, time * 0.2) {
        let points: Vec<Vec3> = (0..=POINTS)
            .map(|step| {
                let turn = step as f32 / POINTS as f32 * TAU / 4.0;
                let up = Vec3::Y * DOME * turn.sin() * grown;
                middle + level(way) * radius * turn.cos() + up
            })
            .collect();
        let shimmer = 0.45 + 0.15 * (time * 2.2 + index as f32 * 1.7).sin();
        let dab = Dab::new(Stroke::Wisp, Look::Frost)
            .seed(index as f32 * 0.2)
            .alpha(shimmer * left);
        brush.canvas.ribbon(dab, &points, |_| 0.12);
    }
    // Small shields all around say what it does.
    for (_, way) in around(8, -time * 0.3) {
        let foot = brush.stand(center + way * radius * 0.95) + Vec3::Y * 0.12;
        let place = Transform::from_translation(foot)
            .with_rotation(turned(way.to_angle()))
            .with_scale(Vec3::splat(0.75 * grown));
        brush
            .canvas
            .solid(Form::Shield, Look::Frost, place, 0.4, 0.0);
    }
}

/// Letters that go around the head, faster and faster, like the time.
fn mind(brush: &mut Brush, time: f32, caster: Vec2) {
    let feet = brush.stand(caster);
    let grown = (time * 5.0).clamp(0.2, 1.0);
    for ring in 0..2 {
        let side = if ring == 0 { 1.0 } else { -1.0 };
        for (index, way) in around(5, side * (time * 1.5 + time * time * 2.0)) {
            let up = CHEST * (0.8 + 0.7 * ring as f32);
            let at = feet + level(way) * (0.95 - 0.2 * ring as f32) + Vec3::Y * up;
            let dab = Dab::new(Stroke::Glyph, Look::Arcane)
                .seed(chance(index + ring * 5, 0.7))
                .alpha(grown);
            brush.face(dab, at, 0.22, 0.0);
        }
    }
    let beat = (time * 4.0).fract();
    let ring = Dab::new(Stroke::Ring, Look::Arcane).age(1.0 - beat);
    brush.lay(ring.alpha(0.8), caster, 1.2, 0.0);
}
