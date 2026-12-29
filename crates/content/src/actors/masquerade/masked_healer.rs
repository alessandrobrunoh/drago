use drago_macros::enemy;

/// It stays behind the others and heals them: the first to look for.
#[enemy(
    key = "masked_healer",
    name = "Maschera con il bastone sacro",
    health = 470.0,
    mana = 150.0,
    mana_regen = 3.5,
    damage = 0.4,
    healing = 0.5,
    magic_defence = 20.0,
    speed = 3.6,
    attack = bolts(14.0, 1.1, 7.0, Light),
    spells = [HolyShield, HolyCircle, HolyTouch, Light],
    gold = between(8, 14),
    fame = 250,
    loot = [any_of(PLATE, 15.0), drop(FrostWolf, 1.0), drop(HealingPotion, 4.0), drop(FireVial, 2.0)],
)]
pub struct MaskedHealer {}
