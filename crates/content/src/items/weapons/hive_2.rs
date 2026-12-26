use crate::items::weapons::hive::Hive;
use drago_macros::item;

#[item(
    key = "hive_2",
    tier = 2,
    like = Hive,
    attack = bolts(27.0, 0.9, 7.0, Leaf),
    healing = 0.1
)]
pub struct Hive2 {}
