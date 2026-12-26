use drago_macros::spell;

#[spell(
    key = "eclipse",
    name = "Eclisse",
    cooldown = 32.0,
    cast_time = NORMAL,
    mana = 50.0,
    school = Magic,
    targeting = Ground,
    range = 8.0,
    look = Dark,
    steps = [
        hit(circle(4.0), &[damage(110.0)]),
        hit(circle(2.8), &[damage(180.0)]).after(0.65),
        hit(circle(1.6), &[damage(310.0)]).after(1.3),
    ],
)]
pub struct Eclipse {}
