use crate::items::weapons::runic::runic_crook::RunicCrook;
use drago_macros::item;

#[item(key = "runic_crook_2", tier = 2, like = RunicCrook, attack = melee(Magic, 41.0, 1.1).reaching(7.0), damage = 0.08)]
pub struct RunicCrook2 {}
