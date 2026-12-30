use drago_macros::item;

#[item(
    key = "leather_jacket",
    name = "Giacca di cuoio",
    weight = 6.0,
    tier = 1,
    slot = Armor,
    health = 100.0,
    damage = 0.1,
    physical_defence = 6.0,
    magic_defence = 6.0,
    spells = [CounterBeat, PatchUp, SmokeScreen],
    recipe = [(Ore, 3), (Wood, 8)],
)]
pub struct LeatherJacket {}
