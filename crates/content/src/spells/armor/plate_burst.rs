use drago_macros::spell;

use crate::{
    definition::{Action, Cast},
    doses::Pierced,
};

#[spell(
    key = "plate_burst",
    name = "Scoppio di piastre",
    cooldown = 22.0,
    cast_time = INSTANT,
    mana = 25.0,
    school = Physical,
    targeting = Caster,
    look = Stone,
    steps = [hit(circle(3.0), &[damage(180.0)])],
    note = "Per 4 s le tue difese calano del 25%, anche se non colpisci nessuno",
)]
pub struct PlateBurst {}

impl Action for PlateBurst {
    fn on_release(&self, cast: &mut dyn Cast) {
        let caster = cast.caster();
        cast.inflict(caster, Pierced.lasting(4.0));
    }
}
