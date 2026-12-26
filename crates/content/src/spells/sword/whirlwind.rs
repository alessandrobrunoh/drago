use drago_macros::spell;

/// Three turns while the caster goes forward. It moves by itself, so an order to
/// walk does not end it.
#[spell(
    key = "whirlwind",
    name = "Turbine",
    cooldown = 14.0,
    cast_time = INSTANT,
    channel = 1.5,
    interruptible = false,
    walk = Free,
    motion = dash(5.0, 1.5),
    mana = 30.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = repeat::<3>(0.5, circle(2.5), &[damage(100.0)]),
)]
pub struct Whirlwind {}
