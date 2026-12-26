use drago_macros::spell;

#[spell(
    key = "big_catch",
    name = "Pesca grossa",
    cooldown = 36.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Physical,
    delivery = piercing(16.0, 0.6),
    targeting = Direction,
    range = 9.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(320.0), pull(9.0)])],
)]
pub struct BigCatch {}
