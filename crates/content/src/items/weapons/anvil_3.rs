use crate::items::weapons::anvil::Anvil;
use drago_macros::item;

#[item(
    key = "anvil_3",
    tier = 3,
    like = Anvil,
    attack = melee(Physical, 56.0, 1.4),
    physical_defence = 21.0
)]
pub struct Anvil3 {}
