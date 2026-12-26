use drago_macros::spell;

#[spell(
    key = "rib_shot",
    name = "Costola",
    cooldown = 30.0,
    cast_time = NORMAL,
    mana = 50.0,
    school = Physical,
    delivery = fan(5, 60.0, 16.0, 0.4),
    is_arrow = true,
    targeting = Direction,
    range = 8.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(330.0)])],
)]
pub struct RibShot {}
