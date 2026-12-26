use crate::items::weapons::banner_spear::BannerSpear;
use drago_macros::item;

#[item(
    key = "banner_spear_2",
    tier = 2,
    like = BannerSpear,
    attack = melee(Physical, 39.0, 1.1).reaching(3.0),
    health = 75.0
)]
pub struct BannerSpear2 {}
