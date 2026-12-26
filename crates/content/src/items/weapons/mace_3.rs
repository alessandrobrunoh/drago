use crate::items::weapons::mace::Mace;
use drago_macros::item;

#[item(
    key = "mace_3",
    tier = 3,
    like = Mace,
    attack = melee(Physical, 46.0, 1.2),
    health = 130.0,
    physical_defence = 13.0
)]
pub struct Mace3 {}
