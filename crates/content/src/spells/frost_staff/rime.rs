use drago_macros::spell;

#[spell(
    key = "rime",
    name = "Brina",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Magic,
    targeting = Ground,
    range = 7.0,
    look = Frost,
    steps = [hit(circle(1.8), &[damage(55.0), inflict(Chilled.lasting(1.0))])],
)]
pub struct Rime {}
