use drago_macros::spell;

/// Its cooldown is longer than that of the other primary spells, or it would
/// keep an enemy away forever.
#[spell(
    key = "shockwave",
    name = "Onda d'urto",
    cooldown = 4.0,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Stone,
    threat = 500.0,
    steps = [hit(cone(3.5, 80.0), &[damage(75.0), push(2.0)])],
)]
pub struct Shockwave {}
