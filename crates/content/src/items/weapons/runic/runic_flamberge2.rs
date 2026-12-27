use crate::items::weapons::runic::runic_flamberge::RunicFlamberge;
use drago_macros::item;

#[item(key = "runic_flamberge_2", tier = 2, like = RunicFlamberge, attack = melee(Physical, 47.0, 1.0).reaching(3.0), damage = 0.08)]
pub struct RunicFlamberge2 {}
