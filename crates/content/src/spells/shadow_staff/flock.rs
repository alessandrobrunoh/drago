use drago_macros::spell;

#[spell(
    key = "flock",
    name = "Stormo",
    cooldown = 28.0,
    cast_time = QUICK,
    mana = 50.0,
    school = Magic,
    delivery = fan(7, 66.0, 11.0, 0.4),
    targeting = Direction,
    range = 9.0,
    look = Dark,
    steps = [hit(Shape::Unit, &[damage(290.0)])],
)]
pub struct Flock {}
