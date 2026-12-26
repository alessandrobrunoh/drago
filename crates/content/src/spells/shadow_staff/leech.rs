use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast};

#[spell(
    key = "leech",
    name = "Sanguisuga",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 6.0,
    look = Dark,
    steps = [hit(Shape::Unit, &[damage(22.0)])],
    note = "Ti cura di 14",
)]
pub struct Leech {}

impl Action for Leech {
    fn on_hit(&self, cast: &mut dyn Cast, _: Entity) {
        let caster = cast.caster();
        cast.heal(caster, 14.0);
    }
}
