use bevy::prelude::Entity;
use drago_macros::spell;

use crate::definition::{Action, Cast, Side};

/// How far the light looks for the next ally.
const JUMP: f32 = 5.0;

#[spell(
    key = "light_chain",
    name = "Catena di luce",
    cooldown = 12.0,
    cast_time = NORMAL,
    mana = 30.0,
    targeting = Unit(Allied),
    range = 8.0,
    look = Light,
    steps = [hit(Shape::Unit, &[heal(50.0)])],
    note = "Poi salta su altri due alleati feriti, ognuno entro 5 caselle dal precedente, e li \
            cura di 25",
)]
pub struct LightChain {}

impl Action for LightChain {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        let mut reached = vec![target];
        let mut last = target;
        for _ in 0..2 {
            let Some(center) = cast.position(last) else {
                return;
            };
            let next = cast
                .around(center, JUMP, Side::Allied)
                .into_iter()
                .filter(|ally| !reached.contains(ally))
                .find(|ally| cast.health(*ally).is_some_and(|health| health < 1.0));
            let Some(next) = next else {
                return;
            };
            cast.heal(next, 25.0);
            reached.push(next);
            last = next;
        }
    }
}
