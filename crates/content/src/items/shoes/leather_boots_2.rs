use crate::items::shoes::leather_boots::LeatherBoots;
use drago_macros::item;

#[item(
    key = "leather_boots_2",
    tier = 2,
    like = LeatherBoots,
    health = 45.0,
    physical_defence = 5.0,
    magic_defence = 5.0,
    speed = 0.11,
    attack_speed = 0.08
)]
pub struct LeatherBoots2 {}
