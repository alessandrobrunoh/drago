use crate::items::weapons::war_bell::WarBell;
use drago_macros::item;

#[item(
    key = "war_bell_2",
    tier = 2,
    like = WarBell,
    attack = melee(Physical, 34.0, 1.1),
    health = 90.0,
    magic_defence = 9.0
)]
pub struct WarBell2 {}
