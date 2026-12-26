use drago_macros::spell;

use crate::{
    definition::{Action, Cast},
    doses,
};

/// Below half health it heals 105 in all: 90 and then the step.
#[spell(
    key = "cold_blood",
    name = "Sangue freddo",
    cooldown = 26.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Frost,
    steps = [hit(Shape::Unit, &[heal(15.0)])],
    note = "Con almeno metà vita attacchi il 60% più veloce per 5 s, altrimenti recuperi altri 90 punti vita",
)]
pub struct ColdBlood {}

impl Action for ColdBlood {
    /// Before the step, which could bring the caster over the half.
    fn on_release(&self, cast: &mut dyn Cast) {
        let caster = cast.caster();
        if cast.health(caster).is_some_and(|health| health < 0.5) {
            cast.heal(caster, 90.0);
        } else {
            cast.inflict(caster, doses::Thrilled.lasting(5.0));
        }
    }
}
