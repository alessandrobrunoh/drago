//! The defences on the ground, and the block of ice, for as long as they last.
//! Each has a picture of its own, to be told apart in a crowd. Where it ends is
//! the border drawn by `render/signals`.

use bevy::prelude::*;

use super::{
    brush::{Brush, CHEST, around, chance, level, swell},
    live::embers,
};
use crate::{
    combat::{
        cast::{ActiveSpell, step_area},
        definition::{Look, Shape},
        spells::SpellId,
    },
    render::scene::{
        effects::{Dab, forms::Form, strokes::Stroke},
        turned,
    },
};

/// Whether its pictures are all here, so that its pulses add nothing.
pub(super) fn is_zone(spell: SpellId) -> bool {
    matches!(
        spell,
        SpellId::DauntingAura
            | SpellId::HallowedGround
            | SpellId::Phalanx
            | SpellId::RunicSanctuary
            | SpellId::IceBlock
    )
}

/// Draws one of them, and says whether this was one.
pub(super) fn lasting(brush: &mut Brush, active: &ActiveSpell, caster: Vec2) -> bool {
    if !is_zone(active.spell) {
        return false;
    }
    let now = brush.now;
    let grown = (active.elapsed * 5.0).min(1.0);
    if active.spell == SpellId::IceBlock {
        ice_block(brush, caster, grown);
        return true;
    }
    let def = active.spell.runic_def(active.rune);
    let Some(step) = def.steps.first() else {
        return true;
    };
    // The time of what is kept on does not run where the rules do.
    let grown = if def.toggle.is_some() { 1.0 } else { grown };
    let area = step_area(def, step, &active.aim, caster, active.aim.point);
    let Shape::Circle { radius } = area.shape else {
        return true;
    };
    let center = area.origin;
    match active.spell {
        // A dark ring that beats like a heart, and arrows that go down all
        // around: who is inside is weaker.
        SpellId::DauntingAura => {
            let beat = (now * 0.8).fract();
            let glow = 0.42 + 0.2 * swell(beat, 0.15, 0.8);
            brush.pool(Look::Dark, center, radius, glow * grown);
            let ring = Dab::new(Stroke::Ring, Look::Rage)
                .measure(radius)
                .age(0.1 + 0.85 * beat);
            brush.lay(ring, center, radius, 0.0);
            for (index, way) in around(8, 0.2) {
                // One yes and one no, so that some are always there.
                let part = (now * 0.8 + 0.5 * (index % 2) as f32).fract();
                let up = Vec3::Y * (0.95 - 0.65 * part);
                let at = brush.stand(center + way * radius * 0.93) + up;
                let dab =
                    Dab::new(Stroke::Chevron, Look::Rage).alpha(swell(part, 0.2, 0.35) * grown);
                brush.face(dab, at, 0.22, 0.0);
            }
        }
        // Golden rays all around, and light that rises from the ground.
        SpellId::HallowedGround => {
            brush.pool(Look::Light, center, radius, 0.42 * grown);
            for (index, way) in around(12, 0.0) {
                let foot = brush.stand(center + way * radius * 0.95);
                let shimmer = 0.4 + 0.25 * (now * 2.2 + index as f32 * 1.3).sin();
                brush.beam(Look::Light, foot, 0.26, 1.5 * grown, shimmer);
            }
            embers(brush, Look::Light, center, radius, now, grown);
        }
        // A row of lances that point outwards, between shields.
        SpellId::Phalanx => {
            for (index, way) in around(14, 0.0) {
                let place = center + way * radius * 0.9;
                if index % 2 == 0 {
                    let size = Vec3::new(1.0, 1.7, 1.0);
                    brush.sprout((Form::Lance, Look::Slash), place, way * 0.55, size, grown);
                } else {
                    let at = brush.stand(place) + Vec3::Y * 0.05;
                    let shield = Transform::from_translation(at)
                        .with_rotation(turned(way.to_angle()))
                        .with_scale(Vec3::splat(0.95 * grown));
                    brush.solid(Form::Shield, Look::Slash, shield, 0.0);
                }
            }
        }
        // Leaves that go round, over ground that has turned green.
        _ => {
            brush.pool(Look::Leaf, center, radius, 0.4 * grown);
            for (index, way) in around(9, now * 0.25) {
                let own = chance(index, 0.7);
                let size = Vec3::splat(0.5 + 0.2 * own);
                let place = center + way * radius * 0.93;
                brush.sprout((Form::Cluster, Look::Leaf), place, way * 0.3, size, grown);
            }
            for (index, way) in around(12, -now * 0.7) {
                let own = chance(index, 0.4);
                let part = (now * 0.4 + own).fract();
                let far = radius * (0.45 + 0.5 * own);
                let at = brush.stand(center + way * far) + Vec3::Y * (0.2 + 1.3 * part);
                let dab = Dab::new(Stroke::Leaf, Look::Leaf).alpha(swell(part, 0.2, 0.3) * grown);
                brush.face(dab, at, 0.17, now * 2.0 + own * 6.0);
            }
        }
    }
    true
}

/// Ice around the body, low enough to see who is inside.
fn ice_block(brush: &mut Brush, caster: Vec2, grown: f32) {
    let feet = brush.stand(caster);
    for (index, way) in around(7, 0.3) {
        let own = chance(index, 0.8);
        let size = Vec3::new(0.95, 1.0 + 0.35 * own, 0.95);
        let place = caster + way * 0.62;
        brush.sprout((Form::Crystal, Look::Frost), place, way * 0.2, size, grown);
        let base = Vec3::splat(0.6 + 0.2 * own);
        let place = caster + way * 0.72;
        brush.sprout((Form::Cluster, Look::Frost), place, way * 0.5, base, grown);
    }
    let skin = Dab::new(Stroke::Bubble, Look::Frost).alpha(0.95 * grown);
    brush.face(skin, feet + Vec3::Y * CHEST, 1.15, 0.0);
    for (index, way) in around(4, brush.now * 0.7) {
        let up = (brush.now * 0.5 + chance(index, 0.1)).fract();
        let at = feet + level(way) * 0.8 + Vec3::Y * 2.0 * up;
        let dab = Dab::new(Stroke::Star, Look::Frost).alpha(swell(up, 0.2, 0.4));
        brush.face(dab, at, 0.15, 0.0);
    }
}
