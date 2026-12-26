use drago_macros::spell;

#[spell(
    key = "winter_breath",
    name = "Fiato d'inverno",
    cooldown = 12.0,
    cast_time = INSTANT,
    channel = 2.0,
    walk = Slowed(0.5),
    mana = 25.0,
    school = Magic,
    targeting = Direction,
    look = Frost,
    steps = repeat::<8>(0.25, cone(5.5, 60.0), &[damage(24.0), inflict(Chilled.lasting(1.0))]),
)]
pub struct WinterBreath {}
