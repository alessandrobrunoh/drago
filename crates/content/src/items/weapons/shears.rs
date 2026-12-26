use drago_macros::item;

#[item(
    key = "shears",
    name = "Forbici",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 25.0, 0.9),
    spells = [
        [Prick, TwinCut, Drip],
        [SmokeStep, DustThrow, KnifeFan, Emerge, AcidVial],
        [CleanCut],
    ],
    recipe = [(Ore, 9), (Wood, 1)],
)]
pub struct Shears {}

#[item(
    key = "shears_2",
    tier = 2,
    like = Shears,
    attack = melee(Physical, 30.0, 0.9),
    damage = 0.08
)]
pub struct Shears2 {}

#[item(
    key = "shears_3",
    tier = 3,
    like = Shears,
    attack = melee(Physical, 37.0, 0.9),
    damage = 0.17
)]
pub struct Shears3 {}
