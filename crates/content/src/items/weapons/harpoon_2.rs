use crate::items::weapons::harpoon::Harpoon;
use drago_macros::item;

#[item(
    key = "harpoon_2",
    tier = 2,
    like = Harpoon,
    attack = melee(Physical, 45.0, 1.2).reaching(3.0),
    damage = 0.08
)]
pub struct Harpoon2 {}
