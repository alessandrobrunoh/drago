use crate::items::weapons::runic::runic_crook::RunicCrook;
use drago_macros::item;

#[item(key = "runic_crook_3", tier = 3, like = RunicCrook, attack = melee(Magic, 49.0, 1.1).reaching(7.0), damage = 0.17)]
pub struct RunicCrook3 {}
