use drago_macros::item;

#[item(
    key = "leather_jacket",
    name = "Giacca di cuoio",
    tier = 1,
    slot = Armor,
    health = 100.0,
    damage = 0.1,
    physical_defence = 6.0,
    magic_defence = 6.0,
    spells = [Bloodthirst, Adrenaline, PatchUp, Caltrops, SmokeScreen],
    recipe = [(Ore, 3), (Wood, 8)],
)]
pub struct LeatherJacket {}

#[item(
    key = "leather_jacket_2",
    tier = 2,
    like = LeatherJacket,
    health = 140.0,
    damage = 0.15,
    physical_defence = 9.0,
    magic_defence = 9.0
)]
pub struct LeatherJacket2 {}

#[item(
    key = "leather_jacket_3",
    tier = 3,
    like = LeatherJacket,
    health = 190.0,
    damage = 0.21,
    physical_defence = 13.0,
    magic_defence = 13.0
)]
pub struct LeatherJacket3 {}
