use crate::items::weapons::runic::runic_recurve::RunicRecurve;
use drago_macros::item;

#[item(key = "runic_recurve_2", tier = 2, like = RunicRecurve, attack = arrows(41.0, 1.0, 8.0), damage = 0.08, penetration = 0.15)]
pub struct RunicRecurve2 {}
