use crate::items::weapons::runic::runic_rod::RunicRod;
use drago_macros::item;

#[item(
    key = "runic_rod_2",
    tier = 2,
    like = RunicRod,
    attack = melee(Magic, 41.0, 1.1).reaching(7.0),
    damage = 0.08,
    healing = 0.08
)]
pub struct RunicRod2 {}
