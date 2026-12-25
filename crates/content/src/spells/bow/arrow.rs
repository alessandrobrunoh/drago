use drago_macros::spell;

#[spell(
    key = "arrow",
    name = "Freccia",
    cooldown = RHYTHM,
    cast_time = QUICK,
    targeting = Unit(Hostile),
    range = 8.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(34.0)])],
)]
pub struct Arrow {}
