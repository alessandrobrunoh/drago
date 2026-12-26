use drago_macros::spell;

/// The shield stands at the far end of the area, which covers only who is behind
/// it. It stays where it was planted. The last protection ends after 4 seconds.
#[spell(
    key = "pavise",
    name = "Pavese",
    cooldown = 18.0,
    cast_time = QUICK,
    mana = 30.0,
    targeting = Direction,
    look = Stone,
    steps = repeat::<8>(0.5, line(2.0, 4.0), &[grant(Guarded)]),
)]
pub struct Pavise {}
