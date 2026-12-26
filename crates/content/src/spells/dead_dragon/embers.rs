use drago_macros::spell;

use crate::{
    definition::Step,
    prelude::{circle, damage, hit},
};

const EMBER: Step = hit(circle(1.4), &[damage(160.0)]);

/// The first one falls where the prey is, the others where it is likely to run.
/// It does not need a cast: the heart does it between a beat and the next.
#[spell(
    key = "embers",
    name = "Pioggia di braci",
    cooldown = 0.5,
    cast_time = INSTANT,
    mana = 0.0,
    school = Magic,
    targeting = Ground,
    range = 13.0,
    look = Fire,
    steps = [
        EMBER.after(1.0),
        EMBER.after(1.3).moved(2.2, -1.2),
        EMBER.after(1.6).moved(-1.4, 2.1),
    ],
)]
pub struct Embers {}
