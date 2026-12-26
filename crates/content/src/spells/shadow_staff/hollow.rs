use drago_macros::spell;

#[spell(
    key = "hollow",
    name = "Vuoto",
    cooldown = 16.0,
    cast_time = NORMAL,
    mana = 25.0,
    school = Magic,
    targeting = Caster,
    look = Dark,
    steps = [hit(circle(4.0), &[damage(100.0), pull(3.0)])],
)]
pub struct Hollow {}
