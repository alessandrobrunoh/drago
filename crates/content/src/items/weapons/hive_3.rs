use crate::items::weapons::hive::Hive;
use drago_macros::item;

#[item(
    key = "hive_3",
    tier = 3,
    like = Hive,
    attack = bolts(32.0, 0.9, 7.0, Leaf),
    healing = 0.22
)]
pub struct Hive3 {}
