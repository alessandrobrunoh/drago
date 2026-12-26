use bevy::prelude::Entity;
use drago_macros::spell;

use crate::{
    StatusId,
    definition::{Action, Cast},
    doses,
};

#[spell(
    key = "shatter",
    name = "Frantuma",
    cooldown = 14.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 6.0,
    look = Frost,
    steps = [hit(Shape::Unit, &[damage(130.0)])],
    note = "Se il nemico è Gelato, lo stordisce per 1 secondo",
)]
pub struct Shatter {}

impl Action for Shatter {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        if cast.has(target, StatusId::Chilled) {
            cast.inflict(target, doses::Stunned.lasting(1.0));
        }
    }
}
