use crate::items::weapons::log_axe::LogAxe;
use drago_macros::item;

#[item(
    key = "log_axe_3",
    tier = 3,
    like = LogAxe,
    attack = melee(Physical, 71.0, 1.25),
    damage = 0.17
)]
pub struct LogAxe3 {}
