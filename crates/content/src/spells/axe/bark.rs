use bevy::prelude::Entity;
use drago_macros::spell;

use crate::{
    definition::{Action, Cast, Side},
    doses,
};

/// Enemies that make the shield grow: with four it absorbs 145.
const MOST_ENEMIES: usize = 4;

#[spell(
    key = "bark",
    name = "Corteccia",
    cooldown = 16.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Leaf,
    steps = [hit(Shape::Unit, &[grant(Warded.shielding(45.0))])],
    note = "Lo Scudo assorbe 25 danni in più per ogni nemico entro 3 caselle, fino a 145",
)]
pub struct Bark {}

impl Action for Bark {
    fn on_hit(&self, cast: &mut dyn Cast, caster: Entity) {
        let Some(at) = cast.position(caster) else {
            return;
        };
        let enemies = cast.around(at, 3.0, Side::Hostile).len().min(MOST_ENEMIES);
        // The larger of two shields stays, so this one replaces that of the step.
        let shield = 45.0 + 25.0 * enemies as f32;
        cast.inflict(caster, doses::Warded.shielding(shield));
    }
}
