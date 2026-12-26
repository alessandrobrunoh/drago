use drago_macros::spell;

#[spell(
    key = "heavy_step",
    name = "Passo pesante",
    cooldown = 20.0,
    cast_time = INSTANT,
    mana = 15.0,
    targeting = Caster,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(Unstoppable)])],
)]
pub struct HeavyStep {}
