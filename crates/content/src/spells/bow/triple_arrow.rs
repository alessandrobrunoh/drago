use drago_macros::spell;

#[spell(
    key = "triple_arrow",
    name = "Tripla freccia",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    delivery = fan(3, 40.0, 15.0, 0.4),
    is_arrow = true,
    targeting = Direction,
    range = 7.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(28.0), inflict(Hampered)])],
)]
pub struct TripleArrow {}
