//! The defences on the ground, and the block of ice, for as long as they last.
//! Each has a picture of its own, to be told apart in a crowd. Where it ends is
//! the border drawn by `render/signals`.

use std::f32::consts::TAU;

use bevy::prelude::*;

use super::live::Picture;
use crate::{
    combat::{
        cast::{ActiveSpell, step_area},
        definition::{Look, Shape},
        spells::SpellId,
    },
    render::frames,
    world::{grid::Map, iso::LAYER_GROUND_SIGNAL},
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
pub(super) fn lasting(
    map: &Map,
    pictures: &mut Vec<Picture>,
    active: &ActiveSpell,
    caster: Vec2,
    now: f32,
) -> bool {
    if !is_zone(active.spell) {
        return false;
    }
    if active.spell == SpellId::IceBlock {
        let frame = &frames::ICE_BLOCK[0][(now * 3.0) as usize % 4];
        // Just in front of who is inside.
        let layer = map.depth(caster) + 0.03;
        pictures.push(Picture::new(frame, map.to_screen(caster), layer, 1.0));
        return true;
    }
    let def = active.spell.runic_def(active.rune);
    let Some(step) = def.steps.first() else {
        return true;
    };
    let area = step_area(def, step, &active.aim, caster, active.aim.point);
    let Shape::Circle { radius } = area.shape else {
        return true;
    };
    // A piece on the border, in front of who is behind it.
    let mut rim = |turn: f32, lift: f32, look: Look, frame: usize| {
        let place = area.origin + Vec2::from_angle(turn) * radius;
        let at = map.to_screen(place) + Vec2::Y * lift;
        let frame = &frames::SPARKS[look as usize][frame];
        pictures.push(Picture::new(frame, at, map.depth(place), 1.0));
    };
    match active.spell {
        // Dark motes that go round slowly.
        SpellId::DauntingAura => {
            for i in 0..18 {
                let turn = i as f32 / 18.0 * TAU + now * 0.6;
                rim(turn, 4.0, Look::Dark, i % 3);
            }
        }
        // Golden light that rises from the ground.
        SpellId::HallowedGround => {
            for i in 0..18 {
                let rise = (now * 0.9 + i as f32 * 0.37).fract();
                rim(i as f32 / 18.0 * TAU, 2.0 + 16.0 * rise, Look::Light, i % 3);
            }
            let frame = &frames::CIRCLES[1][(now * 8.0) as usize % 4];
            let at = map.to_screen(area.origin);
            let layer = LAYER_GROUND_SIGNAL + 1.0;
            pictures.push(Picture::new(frame, at, layer, radius / 3.0));
        }
        // Upright posts of steel, like a row of spears.
        SpellId::Phalanx => {
            for i in 0..8 {
                for level in 0..3 {
                    let turn = i as f32 / 8.0 * TAU;
                    rim(turn, 3.0 + 6.0 * level as f32, Look::Slash, level);
                }
            }
        }
        // Green and blue lights that bob in turn.
        _ => {
            for i in 0..16 {
                let turn = i as f32 / 16.0 * TAU - now * 0.3;
                let lift = 7.0 + 4.0 * (now * 3.0 + i as f32 * 1.7).sin();
                let look = if i % 2 == 0 { Look::Leaf } else { Look::Frost };
                rim(turn, lift, look, i % 3);
            }
        }
    }
    true
}
