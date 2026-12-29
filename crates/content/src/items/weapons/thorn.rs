use drago_macros::item;

#[item(
    key = "thorn",
    name = "Spina",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 31.0, 0.8),
    spells = [
        [Prick, TwinCut, Drip],
        [SmokeStep, DustThrow, KnifeFan, Emerge, AcidVial],
        [SideThorn],
    ],
    recipe = [(Ore, 7), (Wood, 3)],
)]
pub struct Thorn {}
