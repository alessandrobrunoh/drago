use crate::items::weapons::dawn_chime::DawnChime;
use drago_macros::item;

#[item(
    key = "dawn_chime_2",
    tier = 2,
    like = DawnChime,
    attack = bolts(28.0, 1.0, 7.0, Light),
    healing = 0.1
)]
pub struct DawnChime2 {}
