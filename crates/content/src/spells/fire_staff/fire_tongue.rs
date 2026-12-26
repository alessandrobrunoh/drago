use drago_macros::spell;

#[spell(
    key = "fire_tongue",
    name = "Lingua di fuoco",
    cooldown = 12.0,
    cast_time = INSTANT,
    channel = 2.5,
    walk = Slowed(0.4),
    mana = 30.0,
    school = Magic,
    targeting = Direction,
    look = Fire,
    steps = repeat::<10>(0.25, cone(5.0, 50.0), &[damage(16.0), inflict(Burning)]),
)]
pub struct FireTongue {}
