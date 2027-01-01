use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast};

#[spell(
    key = "light",
    name = "Luce",
    cooldown = ENEMY_RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 7.0,
    look = Light,
    steps = [hit(Shape::Unit, &[damage(75.0)])],
    note = "Cura di 10 l'alleato ferito più vicino al nemico, entro 5 caselle",
)]
pub struct Light {}

impl Action for Light {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        if let Some(ally) = cast.nearest_wounded(target, 5.0) {
            cast.heal(ally, 10.0);
        }
    }
}
