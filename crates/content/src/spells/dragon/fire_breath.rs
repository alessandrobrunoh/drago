use drago_macros::spell;

#[spell(
    key = "fire_breath",
    name = "Soffio di fuoco",
    cooldown = 25.0,
    cast_time = SLOW,
    mana = 40.0,
    school = Magic,
    targeting = Direction,
    look = Fire,
    steps = repeat::<4>(0.4, cone(8.0, 60.0), &[damage(110.0), inflict(Burning)]),
)]
pub struct FireBreath {}
