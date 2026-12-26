use crate::items::weapons::sword::Sword;
use drago_macros::item;

#[item(
    key = "sword_3",
    tier = 3,
    like = Sword,
    attack = melee(Physical, 57.0, 1.0),
    damage = 0.17
)]
pub struct Sword3 {}
