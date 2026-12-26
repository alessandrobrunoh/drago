use drago_macros::spell;

#[spell(
    key = "avalanche",
    name = "Valanga",
    cooldown = 32.0,
    cast_time = SLOW,
    mana = 50.0,
    school = Magic,
    targeting = Direction,
    look = Frost,
    steps = [hit(line(8.0, 4.0), &[damage(340.0), push(2.5), inflict(Chilled)])],
)]
pub struct Avalanche {}
