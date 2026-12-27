use crate::items::weapons::dawn_chime::DawnChime;
use drago_macros::item;

#[item(
    key = "dawn_chime_3",
    tier = 3,
    like = DawnChime,
    attack = bolts(34.0, 1.0, 7.0, Light),
    healing = 0.22
)]
pub struct DawnChime3 {}
