use crate::items::weapons::brazier::Brazier;
use drago_macros::item;

#[item(
    key = "brazier_2",
    tier = 2,
    like = Brazier,
    attack = bolts(38.0, 1.1, 7.0, Fire),
    damage = 0.08
)]
pub struct Brazier2 {}
