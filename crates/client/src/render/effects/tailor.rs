//! Spells of cloth and leather.
use bevy::prelude::*;

use super::{live::Picture, stage::Stage};
use crate::{
    combat::{cast::ActiveSpell, shapes::Area, spells::SpellId},
    world::grid::Map,
};

/// One step of a spell. False leaves it to the common pictures.
pub(super) fn show(
    _stage: &mut Stage,
    _spell: SpellId,
    _area: &Area,
    _source: Vec2,
    _target: Vec2,
) -> bool {
    false
}

/// What stays on the screen as long as the spell.
pub(super) fn lasting(
    _map: &Map,
    _pictures: &mut Vec<Picture>,
    _active: &ActiveSpell,
    _caster: Vec2,
) {
}
