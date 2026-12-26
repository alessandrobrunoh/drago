use drago_macros::spell;

#[spell(
    key = "arrow",
    name = "Freccia",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    is_arrow = true,
    targeting = Unit(Hostile),
    range = 8.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(70.0)])],
)]
pub struct Arrow {}
