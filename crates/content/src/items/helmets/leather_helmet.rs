use drago_macros::item;

#[item(
    key = "leather_helmet",
    name = "Elmo di cuoio",
    weight = 3.0,
    tier = 1,
    slot = Helmet,
    health = 50.0,
    damage = 0.05,
    physical_defence = 3.0,
    magic_defence = 3.0,
    spells = [Purify, Whistle, Quarry],
    recipe = [(Ore, 2), (Wood, 5)],
)]
pub struct LeatherHelmet {}
