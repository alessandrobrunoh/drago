use drago_macros::spell;

#[spell(
    key = "ember_mantle",
    name = "Manto di brace",
    cooldown = 16.0,
    cast_time = INSTANT,
    mana = 30.0,
    school = Magic,
    targeting = Caster,
    look = Fire,
    steps = repeat::<7>(0.5, circle(2.2), &[damage(16.0), inflict(Burning.lasting(2.0))]),
)]
pub struct EmberMantle {}
