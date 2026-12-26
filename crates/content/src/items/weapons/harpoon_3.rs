use crate::items::weapons::harpoon::Harpoon;
use drago_macros::item;

#[item(
    key = "harpoon_3",
    tier = 3,
    like = Harpoon,
    attack = melee(Physical, 53.0, 1.2).reaching(3.0),
    damage = 0.17
)]
pub struct Harpoon3 {}
