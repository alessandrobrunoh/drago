use crate::items::weapons::runic::runic_rod::RunicRod;
use drago_macros::item;

#[item(
    key = "runic_rod_3",
    tier = 3,
    like = RunicRod,
    attack = melee(Magic, 49.0, 1.1).reaching(7.0),
    damage = 0.17,
    healing = 0.17
)]
pub struct RunicRod3 {}
