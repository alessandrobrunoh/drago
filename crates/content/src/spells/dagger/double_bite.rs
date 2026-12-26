use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast};

#[spell(
    key = "double_bite",
    name = "Morso doppio",
    cooldown = 34.0,
    cast_time = QUICK,
    mana = 50.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.0,
    look = Slash,
    steps = repeat::<2>(0.12, Shape::Unit, &[damage(210.0)]),
    note = "Ogni morso a segno cura di 30 chi attacca",
)]
pub struct DoubleBite {}

impl Action for DoubleBite {
    fn on_hit(&self, cast: &mut dyn Cast, _: Entity) {
        let caster = cast.caster();
        cast.heal(caster, 30.0);
    }
}
