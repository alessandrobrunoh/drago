use drago_macros::spell;

/// Slow enough to be dodged by who sees it coming.
#[spell(
    key = "thrown_blade",
    name = "Lama lanciata",
    cooldown = 14.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Physical,
    delivery = piercing(8.0, 0.8),
    targeting = Direction,
    range = 7.0,
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(150.0)])],
)]
pub struct ThrownBlade {}
