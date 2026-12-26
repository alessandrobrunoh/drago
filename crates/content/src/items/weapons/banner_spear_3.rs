use crate::items::weapons::banner_spear::BannerSpear;
use drago_macros::item;

#[item(
    key = "banner_spear_3",
    tier = 3,
    like = BannerSpear,
    attack = melee(Physical, 48.0, 1.1).reaching(3.0),
    health = 110.0
)]
pub struct BannerSpear3 {}
