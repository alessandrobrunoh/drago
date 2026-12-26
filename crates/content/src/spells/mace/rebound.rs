use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast, Side};

#[spell(
    key = "rebound",
    name = "Rimbalzo",
    cooldown = 12.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.5,
    look = Stone,
    threat = 400.0,
    steps = [hit(Shape::Unit, &[damage(115.0)])],
    note = "Il colpo salta sui due nemici più vicini entro 4 caselle, con metà danno",
)]
pub struct Rebound {}

impl Action for Rebound {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        let Some(at) = cast.position(target) else {
            return;
        };
        let near = cast.around(at, 4.0, Side::Hostile);
        for other in near.into_iter().filter(|other| *other != target).take(2) {
            cast.damage(other, 57.5);
        }
    }
}
