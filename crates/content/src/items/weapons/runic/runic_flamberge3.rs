use drago_macros::item;

#[item(key = "runic_flamberge_3", tier = 3, like = RunicFlamberge, attack = melee(Physical, 57.0, 1.0).reaching(3.0), damage = 0.17)]
pub struct RunicFlamberge3 {}
