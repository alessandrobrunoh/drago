use drago_macros::spell;

#[spell(
    key = "curse",
    name = "Maledizione",
    cooldown = 6.0,
    cast_time = NORMAL,
    mana = 15.0,
    school = Magic,
    targeting = Unit(Hostile),
    range = 6.0,
    look = Dark,
    steps = [hit(Shape::Unit, &[damage(100.0), inflict(Cursed)])],
)]
pub struct Curse {}
