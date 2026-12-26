use crate::items::shoes::leather_boots::LeatherBoots;
use drago_macros::item;

#[item(
    key = "leather_boots_3",
    tier = 3,
    like = LeatherBoots,
    health = 60.0,
    physical_defence = 8.0,
    magic_defence = 8.0,
    speed = 0.12,
    attack_speed = 0.12
)]
pub struct LeatherBoots3 {}
