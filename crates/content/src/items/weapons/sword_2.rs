use crate::items::weapons::sword::Sword;
use drago_macros::item;

#[item(
    key = "sword_2",
    tier = 2,
    like = Sword,
    attack = melee(Physical, 47.0, 1.0),
    damage = 0.08
)]
pub struct Sword2 {}
