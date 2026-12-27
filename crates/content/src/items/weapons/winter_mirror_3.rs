use crate::items::weapons::winter_mirror::WinterMirror;
use drago_macros::item;

#[item(
    key = "winter_mirror_3",
    tier = 3,
    like = WinterMirror,
    attack = bolts(38.0, 1.0, 7.0, Frost),
    damage = 0.17
)]
pub struct WinterMirror3 {}
