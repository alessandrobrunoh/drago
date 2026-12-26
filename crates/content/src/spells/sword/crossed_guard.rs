use drago_macros::spell;

#[spell(
    key = "crossed_guard",
    name = "Guardia incrociata",
    cooldown = 16.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(Parrying)])],
)]
pub struct CrossedGuard {}
