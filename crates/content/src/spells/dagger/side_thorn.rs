use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast};

#[spell(
    key = "side_thorn",
    name = "Spina nel fianco",
    cooldown = 32.0,
    cast_time = QUICK,
    mana = 50.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.0,
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(180.0)])],
    note = "Se dopo il colpo al nemico resta meno di un terzo della salute, subisce altri 120 danni",
)]
pub struct SideThorn {}

impl Action for SideThorn {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        if cast
            .health(target)
            .is_some_and(|hp| hp > 0.0 && hp < 1.0 / 3.0)
        {
            cast.damage(target, 120.0);
        }
    }
}
