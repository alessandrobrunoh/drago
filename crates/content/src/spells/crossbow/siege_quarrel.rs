use drago_macros::spell;

#[spell(
    key = "siege_quarrel",
    name = "Dardo da assedio",
    cooldown = 35.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Physical,
    delivery = piercing(8.0, 0.85),
    is_arrow = true,
    targeting = Direction,
    range = 11.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(620.0)])],
)]
pub struct SiegeQuarrel {}
