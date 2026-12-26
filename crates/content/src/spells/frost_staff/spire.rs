use drago_macros::spell;

#[spell(
    key = "spire",
    name = "Guglia",
    cooldown = 30.0,
    cast_time = SLOW,
    mana = 50.0,
    school = Magic,
    targeting = Ground,
    range = 10.0,
    look = Frost,
    steps = [hit(circle(1.5), &[damage(520.0), inflict(Stunned.lasting(1.8))]).after(1.0)],
)]
pub struct Spire {}
