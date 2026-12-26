use drago_macros::spell;

#[spell(
    key = "quarrel",
    name = "Dardo",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    delivery = projectile(18.0, 0.4),
    is_arrow = true,
    targeting = Direction,
    range = 9.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(85.0)])],
)]
pub struct Quarrel {}
