use crate::items::weapons::mace::Mace;
use drago_macros::item;

#[item(
    key = "mace_2",
    tier = 2,
    like = Mace,
    attack = melee(Physical, 38.0, 1.2),
    health = 90.0,
    physical_defence = 9.0
)]
pub struct Mace2 {}
