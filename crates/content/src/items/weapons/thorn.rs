use drago_macros::item;

#[item(
    key = "thorn",
    name = "Spina",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 22.0, 0.8),
    spells = [
        [Prick, TwinCut, Drip],
        [SmokeStep, DustThrow, KnifeFan, Emerge, AcidVial],
        [SideThorn],
    ],
    recipe = [(Ore, 7), (Wood, 3)],
)]
pub struct Thorn {}

#[item(
    key = "thorn_2",
    tier = 2,
    like = Thorn,
    attack = melee(Physical, 27.0, 0.8),
    damage = 0.08
)]
pub struct Thorn2 {}

#[item(
    key = "thorn_3",
    tier = 3,
    like = Thorn,
    attack = melee(Physical, 33.0, 0.8),
    damage = 0.17
)]
pub struct Thorn3 {}
