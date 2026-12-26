use bevy::prelude::Entity;
use drago_macros::spell;

use crate::{
    StatusId,
    definition::{Action, Cast},
};

#[spell(
    key = "spark",
    name = "Favilla",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 7.0,
    look = Fire,
    steps = [hit(Shape::Unit, &[damage(52.0)])],
    note = "Se il nemico sta già bruciando subisce altri 30 danni",
)]
pub struct Spark {}

impl Action for Spark {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        if cast.has(target, StatusId::Burning) {
            cast.damage(target, 30.0);
        }
    }
}
