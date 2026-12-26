use drago_macros::spell;

#[spell(
    key = "barbed_quarrel",
    name = "Dardo uncinato",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    delivery = projectile(15.0, 0.45),
    is_arrow = true,
    targeting = Direction,
    range = 8.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(58.0), inflict(Hampered)])],
)]
pub struct BarbedQuarrel {}
