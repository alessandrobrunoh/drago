use drago_macros::spell;

#[spell(
    key = "vow",
    name = "Voto",
    cooldown = 30.0,
    cast_time = QUICK,
    mana = 50.0,
    targeting = Unit(Allied),
    range = 8.0,
    look = Light,
    steps = [hit(Shape::Unit, &[cleanse(), heal(250.0), grant(Guarded.lasting(4.0))])],
)]
pub struct Vow {}
