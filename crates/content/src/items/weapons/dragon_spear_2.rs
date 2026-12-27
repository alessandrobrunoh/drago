use crate::items::weapons::dragon_spear::DragonSpear;
use drago_macros::item;

#[item(
    key = "dragon_spear_2",
    tier = 2,
    like = DragonSpear,
    attack = melee(Physical, 40.0, 1.1).reaching(3.0),
    damage = 0.78
)]
pub struct DragonSpear2 {}
