use drago_macros::spell;

#[spell(
    key = "stain",
    name = "Macchia",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Ground,
    range = 7.0,
    look = Dark,
    steps = [hit(circle(1.6), &[damage(55.0), inflict(Weakened.lasting(1.0))])],
)]
pub struct Stain {}
