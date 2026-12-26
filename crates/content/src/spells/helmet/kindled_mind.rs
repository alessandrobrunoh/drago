use drago_macros::spell;

#[spell(
    key = "kindled_mind",
    name = "Mente accesa",
    cooldown = 30.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Light,
    steps = [hit(Shape::Unit, &[grant(Kindled)])],
)]
pub struct KindledMind {}
