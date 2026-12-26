use crate::items::weapons::brazier::Brazier;
use drago_macros::item;

#[item(
    key = "brazier_3",
    tier = 3,
    like = Brazier,
    attack = bolts(46.0, 1.1, 7.0, Fire),
    damage = 0.17
)]
pub struct Brazier3 {}
