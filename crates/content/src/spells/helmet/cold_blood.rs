use drago_macros::spell;

use crate::{
    definition::{Action, Cast},
    doses,
};

/// Below half health it heals 140 in all: 120 and then the step.
#[spell(
    key = "cold_blood",
    name = "Sangue freddo",
    cooldown = 26.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Frost,
    steps = [hit(Shape::Unit, &[heal(20.0)])],
    note = "Con almeno metà vita attacchi il 60% più veloce per 5 s, altrimenti recuperi altri 120 punti vita",
)]
pub struct ColdBlood {}

impl Action for ColdBlood {
    /// Before the step, which could bring the caster over the half.
    fn on_release(&self, cast: &mut dyn Cast) {
        let caster = cast.caster();
        if cast.health(caster).is_some_and(|health| health < 0.5) {
            cast.heal(caster, 120.0);
        } else {
            cast.inflict(caster, doses::Thrilled.lasting(5.0));
        }
    }
}
