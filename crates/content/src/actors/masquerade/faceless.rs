use drago_macros::enemy;

/// With its own face, that is without any. The rest of the fight is in the rules.
#[enemy(
    key = "faceless",
    name = "Il Senza Volto",
    health = 16_000.0,
    mana = 600.0,
    mana_regen = 12.0,
    damage = 0.8,
    healing = 0.8,
    physical_defence = 20.0,
    magic_defence = 20.0,
    speed = 3.6,
    attack = melee(Physical, 60.0, 1.1),
    immune_to = [
        Control::Stun,
        Control::Silence,
        Control::Taunt,
        Control::Shove,
    ],
    radius = 0.45,
    spells = [VainCurse, MirrorCut],
    gold = between(120, 200),
    fame = 5_000,
    loot = [any_of(PIECES, 50.0)],
)]
pub struct Faceless {}
