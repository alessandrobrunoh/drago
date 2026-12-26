use drago_macros::spell;

#[spell(
    key = "heavy_arrow",
    name = "Freccia pesante",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    delivery = projectile(14.0, 0.5),
    is_arrow = true,
    targeting = Direction,
    range = 8.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(30.0), push(0.8)])],
)]
pub struct HeavyArrow {}
