use drago_macros::item;

#[item(
    key = "leather_helmet",
    name = "Elmo di cuoio",
    tier = 1,
    slot = Helmet,
    health = 50.0,
    damage = 0.05,
    physical_defence = 3.0,
    magic_defence = 3.0,
    spells = [WarCry, Purify, Quarry, ColdBlood, Whistle],
    recipe = [(Ore, 2), (Wood, 5)],
)]
pub struct LeatherHelmet {}

#[item(
    key = "leather_helmet_2",
    tier = 2,
    like = LeatherHelmet,
    health = 70.0,
    damage = 0.08,
    physical_defence = 5.0,
    magic_defence = 5.0
)]
pub struct LeatherHelmet2 {}

#[item(
    key = "leather_helmet_3",
    tier = 3,
    like = LeatherHelmet,
    health = 95.0,
    damage = 0.12,
    physical_defence = 8.0,
    magic_defence = 8.0
)]
pub struct LeatherHelmet3 {}
