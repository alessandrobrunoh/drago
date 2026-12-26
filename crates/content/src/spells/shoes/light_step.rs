use drago_macros::spell;

#[spell(
    key = "light_step",
    name = "Passo di luce",
    cooldown = 16.0,
    cast_time = INSTANT,
    motion = blink(4.0),
    mana = 20.0,
    targeting = Direction,
    look = Light,
    steps = [],
)]
pub struct LightStep {}
