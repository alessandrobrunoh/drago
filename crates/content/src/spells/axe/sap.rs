use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast};

#[spell(
    key = "sap",
    name = "Linfa",
    cooldown = 16.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Caster,
    look = Leaf,
    steps = [hit(circle(3.0), &[damage(150.0)])],
    note = "Recuperi 15 punti vita per ogni nemico colpito",
)]
pub struct Sap {}

impl Action for Sap {
    fn on_hit(&self, cast: &mut dyn Cast, _: Entity) {
        let caster = cast.caster();
        cast.heal(caster, 15.0);
    }
}
