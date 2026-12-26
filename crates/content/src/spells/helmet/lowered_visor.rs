use drago_macros::spell;

#[spell(
    key = "lowered_visor",
    name = "Visiera calata",
    cooldown = 24.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(Visored)])],
)]
pub struct LoweredVisor {}
