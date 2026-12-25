use drago_macros::spell;

#[spell(
    key = "scales",
    name = "Scaglie",
    cooldown = 14.0,
    cast_time = INSTANT,
    targeting = Caster,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(Scaled)])],
)]
pub struct Scales {}
