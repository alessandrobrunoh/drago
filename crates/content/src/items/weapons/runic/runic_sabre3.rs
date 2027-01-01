use crate::items::weapons::runic::runic_sabre::RunicSabre;
use drago_macros::item;

#[item(
    key = "runic_sabre_3",
    tier = 3,
    like = RunicSabre,
    attack = melee(Physical, 57.0, 1.0).reaching(3.0),
    damage = 0.17,
    healing = 0.17
)]
pub struct RunicSabre3 {}
