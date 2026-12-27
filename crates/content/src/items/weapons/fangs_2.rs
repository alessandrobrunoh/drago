use crate::items::weapons::fangs::Fangs;
use drago_macros::item;

#[item(
    key = "fangs_2",
    tier = 2,
    like = Fangs,
    attack = melee(Physical, 34.0, 0.72),
    damage = 0.08
)]
pub struct Fangs2 {}
