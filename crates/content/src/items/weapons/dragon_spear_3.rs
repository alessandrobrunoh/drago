use crate::items::weapons::dragon_spear::DragonSpear;
use drago_macros::item;

#[item(
    key = "dragon_spear_3",
    tier = 3,
    like = DragonSpear,
    attack = melee(Physical, 47.0, 1.1).reaching(3.0),
    damage = 0.9
)]
pub struct DragonSpear3 {}
