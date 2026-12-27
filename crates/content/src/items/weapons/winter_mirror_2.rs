use crate::items::weapons::winter_mirror::WinterMirror;
use drago_macros::item;

#[item(
    key = "winter_mirror_2",
    tier = 2,
    like = WinterMirror,
    attack = bolts(31.0, 1.0, 7.0, Frost),
    damage = 0.08
)]
pub struct WinterMirror2 {}
