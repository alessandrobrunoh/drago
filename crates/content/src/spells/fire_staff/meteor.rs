use drago_macros::spell;

#[spell(
    key = "meteor",
    name = "Meteorite",
    cooldown = 28.0,
    cast_time = SLOW,
    mana = 45.0,
    school = Magic,
    targeting = Ground,
    range = 10.0,
    look = Fire,
    steps = [hit(circle(3.0), &[damage(360.0), inflict(Burning.dealing(15.0))]).after(0.8)],
)]
pub struct Meteor {}
