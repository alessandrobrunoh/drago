use bevy::prelude::Entity;
use drago_macros::spell;

use crate::{
    StatusId,
    definition::{Action, Cast},
};

/// It does not chill: the others prepare the target, this one makes use of it.
#[spell(
    key = "snowball",
    name = "Palla di neve",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    delivery = projectile(12.0, 0.6),
    targeting = Direction,
    range = 8.0,
    look = Frost,
    steps = [hit(Shape::Unit, &[damage(54.0)])],
    note = "Altri 26 danni se il nemico è Gelato",
)]
pub struct Snowball {}

impl Action for Snowball {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        if cast.has(target, StatusId::Chilled) {
            cast.damage(target, 26.0);
        }
    }
}
