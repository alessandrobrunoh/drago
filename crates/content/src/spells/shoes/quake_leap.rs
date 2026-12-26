use drago_macros::spell;

#[spell(
    key = "quake_leap",
    name = "Salto sismico",
    cooldown = 16.0,
    cast_time = INSTANT,
    motion = dash(4.0, 0.3),
    mana = 20.0,
    school = Physical,
    targeting = Direction,
    look = Stone,
    // On landing.
    steps = [hit(circle(2.0), &[damage(50.0), inflict(Staggered)]).after(0.3)],
)]
pub struct QuakeLeap {}
