use drago_macros::item;

#[item(
    key = "shears",
    name = "Forbici",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 35.0, 0.9),
    spells = [
        [Prick, TwinCut, Drip],
        [SmokeStep, DustThrow, KnifeFan, Emerge, AcidVial],
        [CleanCut],
    ],
    recipe = [(Ore, 9), (Wood, 1)],
)]
pub struct Shears {}
