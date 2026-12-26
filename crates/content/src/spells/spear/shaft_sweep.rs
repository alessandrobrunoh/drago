use drago_macros::spell;

#[spell(
    key = "shaft_sweep",
    name = "Asta",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(3.0, 100.0), &[damage(24.0), inflict(Staggered.lasting(0.8))])],
)]
pub struct ShaftSweep {}
