use drago_macros::item;

#[item(
    key = "fangs",
    name = "Zanne",
    tier = 1,
    slot = Weapon,
    attack = melee(Physical, 20.0, 0.72),
    spells = [
        [Prick, TwinCut, Drip],
        [SmokeStep, DustThrow, KnifeFan, Emerge, AcidVial],
        [DoubleBite],
    ],
    recipe = [(Ore, 6), (Stone, 4)],
)]
pub struct Fangs {}

#[item(
    key = "fangs_2",
    tier = 2,
    like = Fangs,
    attack = melee(Physical, 24.0, 0.72),
    damage = 0.08
)]
pub struct Fangs2 {}

#[item(
    key = "fangs_3",
    tier = 3,
    like = Fangs,
    attack = melee(Physical, 29.0, 0.72),
    damage = 0.17
)]
pub struct Fangs3 {}
