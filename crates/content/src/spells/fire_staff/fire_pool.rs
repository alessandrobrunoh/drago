use drago_macros::spell;

/// It costs nothing but comes back slowly, or it would cover the whole ground.
#[spell(
    key = "fire_pool",
    name = "Pozza di fuoco",
    cooldown = 4.0,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Ground,
    range = 8.0,
    look = Fire,
    steps = repeat::<4>(0.7, circle(1.8), &[damage(14.0), inflict(Burning)]),
)]
pub struct FirePool {}
