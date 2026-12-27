use crate::items::weapons::anvil::Anvil;
use drago_macros::item;

#[item(
    key = "anvil_2",
    tier = 2,
    like = Anvil,
    attack = melee(Physical, 46.0, 1.4),
    physical_defence = 15.0
)]
pub struct Anvil2 {}
