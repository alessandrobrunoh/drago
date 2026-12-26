use drago_macros::spell;

use crate::{
    definition::{Action, Cast, Side},
    doses,
};

#[spell(
    key = "on_the_trail",
    name = "Sulle tracce",
    cooldown = 20.0,
    cast_time = INSTANT,
    mana = 15.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(Shape::Unit, &[grant(Hasted.lasting(2.0))])],
    note = "Dura 6 s se entro 12 caselle c'è un nemico sotto metà vita",
)]
pub struct OnTheTrail {}

impl Action for OnTheTrail {
    /// The step that follows never makes it shorter.
    fn on_release(&self, cast: &mut dyn Cast) {
        let caster = cast.caster();
        let Some(center) = cast.position(caster) else {
            return;
        };
        let has_prey = cast
            .around(center, 12.0, Side::Hostile)
            .into_iter()
            .any(|enemy| cast.health(enemy).is_some_and(|health| health < 0.5));
        if has_prey {
            cast.inflict(caster, doses::Hasted.lasting(6.0));
        }
    }
}
