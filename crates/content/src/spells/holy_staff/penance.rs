use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast};

/// `Light` heals who fights next to the enemy, this who stays with the caster.
#[spell(
    key = "penance",
    name = "Penitenza",
    cooldown = 12.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 7.0,
    look = Light,
    steps = [hit(Shape::Unit, &[damage(120.0)])],
    note = "Cura di 45 l'alleato ferito più vicino a te, entro 8 caselle. Se sei ferito, sei tu",
)]
pub struct Penance {}

impl Action for Penance {
    fn on_hit(&self, cast: &mut dyn Cast, _: Entity) {
        let caster = cast.caster();
        if let Some(ally) = cast.nearest_wounded(caster, 8.0) {
            cast.heal(ally, 45.0);
        }
    }
}
