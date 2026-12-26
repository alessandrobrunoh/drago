use bevy::prelude::Entity;
use drago_macros::spell;

use crate::{
    definition::{Action, Cast, Side},
    doses::Warded,
};

/// Whoever casts it counts as an ally.
const SHARE: f32 = 40.0;
const MOST: f32 = 160.0;
const RADIUS: f32 = 6.0;

#[spell(
    key = "rally",
    name = "Adunata",
    cooldown = 30.0,
    cast_time = INSTANT,
    mana = 30.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(circle(RADIUS), &[grant(Warded.shielding(SHARE))])],
    note = "Lo Scudo assorbe 40 danni in più per ogni altro alleato presente, fino a 160",
)]
pub struct Rally {}

impl Action for Rally {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        let Some(center) = cast.position(cast.caster()) else {
            return;
        };
        let allies = cast.around(center, RADIUS, Side::Allied).len();
        // The largest shield stays, so this replaces the one of the step.
        let shield = (SHARE * allies as f32).min(MOST);
        cast.inflict(target, Warded.shielding(shield));
    }
}
