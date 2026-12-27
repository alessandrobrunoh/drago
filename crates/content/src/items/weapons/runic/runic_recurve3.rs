use crate::items::weapons::runic::runic_recurve::RunicRecurve;
use drago_macros::item;

#[item(key = "runic_recurve_3", tier = 3, like = RunicRecurve, attack = arrows(49.0, 1.0, 8.0), damage = 0.17, penetration = 0.2)]
pub struct RunicRecurve3 {}
