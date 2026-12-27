use crate::items::weapons::reliquary::Reliquary;
use drago_macros::item;

#[item(
    key = "reliquary_2",
    tier = 2,
    like = Reliquary,
    attack = bolts(35.0, 1.2, 7.0, Light),
    healing = 0.1
)]
pub struct Reliquary2 {}
