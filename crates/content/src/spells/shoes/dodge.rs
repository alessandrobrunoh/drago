use drago_macros::spell;

#[spell(
    key = "dodge",
    name = "Capriola",
    cooldown = 10.0,
    cast_time = INSTANT,
    motion = dash(3.5, 0.2),
    mana = 10.0,
    targeting = Direction,
    look = Slash,
    steps = [],
)]
pub struct Dodge {}
