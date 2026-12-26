use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast};

#[spell(
    key = "javelin",
    name = "Giavellotto",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    delivery = projectile(15.0, 0.4),
    targeting = Direction,
    range = 10.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(95.0)])],
    note = "Più è lontano chi colpisci, più fa male: fino a 95 danni in più a 10 caselle",
)]
pub struct Javelin {}

impl Action for Javelin {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        let (Some(from), Some(to)) = (cast.position(cast.caster()), cast.position(target)) else {
            return;
        };
        let share = (from.distance(to) / 10.0).min(1.0);
        cast.damage(target, 95.0 * share);
    }
}
