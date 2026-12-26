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
