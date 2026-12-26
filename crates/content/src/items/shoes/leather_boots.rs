use drago_macros::item;

#[item(
    key = "leather_boots",
    name = "Stivali di cuoio",
    tier = 1,
    slot = Shoes,
    health = 30.0,
    physical_defence = 3.0,
    magic_defence = 3.0,
    speed = 0.1,
    attack_speed = 0.05,
    spells = [Sprint, Dodge, FrostField, Trip, OnTheTrail],
    recipe = [(Ore, 2), (Wood, 4)],
)]
pub struct LeatherBoots {}

#[item(
    key = "leather_boots_2",
    tier = 2,
    like = LeatherBoots,
    health = 45.0,
    physical_defence = 5.0,
    magic_defence = 5.0,
    speed = 0.11,
    attack_speed = 0.08
)]
pub struct LeatherBoots2 {}

#[item(
    key = "leather_boots_3",
    tier = 3,
    like = LeatherBoots,
    health = 60.0,
    physical_defence = 8.0,
    magic_defence = 8.0,
    speed = 0.12,
    attack_speed = 0.12
)]
pub struct LeatherBoots3 {}
