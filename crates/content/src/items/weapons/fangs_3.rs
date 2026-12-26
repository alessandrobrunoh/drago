use crate::items::weapons::fangs::Fangs;
use drago_macros::item;

#[item(
    key = "fangs_3",
    tier = 3,
    like = Fangs,
    attack = melee(Physical, 41.0, 0.72),
    damage = 0.17
)]
pub struct Fangs3 {}
