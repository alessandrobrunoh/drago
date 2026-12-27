use drago_macros::enemy;

/// Lives for the light of the braziers. Where it goes, and what it does without
/// a light, is in the rules of its lighthouse.
#[enemy(
    key = "great_moth",
    name = "La Falena",
    health = 15_000.0,
    mana = 1000.0,
    mana_regen = 20.0,
    damage = 1.0,
    physical_defence = 15.0,
    magic_defence = 15.0,
    speed = 3.4,
    attack = melee(Physical, 65.0, 1.5).reaching(3.2),
    immune_to = [
        Control::Stun,
        Control::Root,
        Control::Silence,
        Control::Taunt,
        Control::Shove,
    ],
    radius = 1.1,
    spells = [Swoop, WingDust, Gale],
    gold = between(120, 200),
    fame = 5_000,
    loot = [any_of(PIECES, 50.0)],
)]
pub struct GreatMoth {}
