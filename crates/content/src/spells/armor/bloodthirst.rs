use drago_macros::spell;

#[spell(
    key = "bloodthirst",
    name = "Sete di sangue",
    cooldown = 28.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(Shape::Unit, &[grant(Bloodthirsty)])],
)]
pub struct Bloodthirst {}
