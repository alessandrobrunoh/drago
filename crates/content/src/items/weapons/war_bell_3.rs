use crate::items::weapons::war_bell::WarBell;
use drago_macros::item;

#[item(
    key = "war_bell_3",
    tier = 3,
    like = WarBell,
    attack = melee(Physical, 41.0, 1.1),
    health = 130.0,
    magic_defence = 13.0
)]
pub struct WarBell3 {}
