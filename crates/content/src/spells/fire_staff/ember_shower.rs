use drago_macros::spell;

#[spell(
    key = "ember_shower",
    name = "Pioggia di tizzoni",
    cooldown = 32.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Magic,
    targeting = Ground,
    range = 9.0,
    look = Fire,
    steps = repeat::<8>(0.4, circle(3.0), &[damage(75.0)]),
)]
pub struct EmberShower {}
