use drago_macros::item;

#[item(
    key = "fangs",
    name = "Zanne",
    weight = 7.0,
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 28.0, 0.72),
    spells = [
        [Prick, TwinCut, Drip],
        [SmokeStep, DustThrow, KnifeFan, Emerge, AcidVial],
        [DoubleBite],
    ],
    recipe = [(Ore, 6), (Stone, 4)],
)]
pub struct Fangs {}
