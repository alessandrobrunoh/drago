use bevy::prelude::Entity;
use drago_macros::spell;

use crate::{
    StatusId,
    definition::{Action, Cast},
    doses,
};

/// A silence at each beat would spend the whole resistance in the first two
/// seconds. So a beat silences only who can speak: 2 seconds, then 1, then half.
#[spell(
    key = "black_mist",
    name = "Nebbia nera",
    cooldown = 18.0,
    cast_time = NORMAL,
    mana = 30.0,
    school = Magic,
    targeting = Ground,
    range = 7.0,
    look = Dark,
    steps = repeat::<6>(0.8, circle(2.8), &[damage(15.0)]),
    note = "Mette in Silenzio per 2 secondi chi ci sta dentro, e di nuovo appena torna a parlare",
)]
pub struct BlackMist {}

impl Action for BlackMist {
    fn on_hit(&self, cast: &mut dyn Cast, target: Entity) {
        if !cast.has(target, StatusId::Silenced) {
            cast.inflict(target, doses::Silenced.lasting(2.0));
        }
    }
}
