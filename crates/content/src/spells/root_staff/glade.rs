use drago_macros::spell;

#[spell(
    key = "glade",
    name = "Radura",
    cooldown = 12.0,
    cast_time = NORMAL,
    mana = 25.0,
    targeting = Ground,
    range = 7.0,
    look = Leaf,
    steps = repeat::<5>(0.8, circle(3.0), &[heal(20.0)]),
)]
pub struct Glade {}
