use drago_macros::spell;

/// Who has been on it stays protected even after leaving.
#[spell(
    key = "moss",
    name = "Muschio",
    cooldown = 18.0,
    cast_time = NORMAL,
    mana = 30.0,
    targeting = Ground,
    range = 7.0,
    look = Leaf,
    steps = repeat::<4>(1.0, circle(3.0), &[cleanse(), grant(Guarded.lasting(3.0))]),
)]
pub struct Moss {}
