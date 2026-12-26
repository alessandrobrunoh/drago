use bevy::prelude::Entity;
use drago_macros::spell;

use crate::{
    StatusId,
    definition::{Action, Cast},
};

/// A step needs an effect to reach someone, so everybody feels a little heat.
#[spell(
    key = "flare_up",
    name = "Vampata",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 30.0,
    school = Magic,
    targeting = Caster,
    look = Fire,
    steps = [hit(circle(7.0), &[damage(10.0)])],
    note = "Chi sta bruciando scoppia: 60 danni per ogni Bruciatura",
)]
pub struct FlareUp {}

impl Action for FlareUp {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        let burns = cast.stacks(target, StatusId::Burning);
        if burns > 0 {
            cast.damage(target, 60.0 * f32::from(burns));
        }
    }
}
