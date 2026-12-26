use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast};

#[spell(
    key = "light",
    name = "Luce",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 7.0,
    look = Light,
    steps = [hit(Shape::Unit, &[damage(40.0)])],
    note = "Cura di 15 l'alleato ferito più vicino al nemico, entro 5 caselle",
)]
pub struct Light {}

impl Action for Light {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        if let Some(ally) = cast.nearest_wounded(target, 5.0) {
            cast.heal(ally, 15.0);
        }
    }
}
