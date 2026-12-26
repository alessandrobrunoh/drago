use crate::items::weapons::log_axe::LogAxe;
use drago_macros::item;

#[item(
    key = "log_axe_2",
    tier = 2,
    like = LogAxe,
    attack = melee(Physical, 59.0, 1.25),
    damage = 0.08
)]
pub struct LogAxe2 {}
