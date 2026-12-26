use crate::items::weapons::reliquary::Reliquary;
use drago_macros::item;

#[item(
    key = "reliquary_3",
    tier = 3,
    like = Reliquary,
    attack = bolts(42.0, 1.2, 7.0, Light),
    healing = 0.22
)]
pub struct Reliquary3 {}
