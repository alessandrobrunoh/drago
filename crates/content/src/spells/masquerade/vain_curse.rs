use drago_macros::spell;

/// A dark mirror on the ground: who stands on it to look at themselves pays for
/// it.
#[spell(
    key = "vain_curse",
    name = "Maledizione vanitosa",
    cooldown = 9.0,
    cast_time = NORMAL,
    mana = 0.0,
    school = Magic,
    targeting = Ground,
    range = 8.0,
    look = Dark,
    steps = repeat::<5>(0.8, circle(2.2), &[damage(32.0), inflict(Cursed.lasting(1.5))]),
)]
pub struct VainCurse {}
