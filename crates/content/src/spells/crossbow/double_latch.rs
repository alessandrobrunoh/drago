use drago_macros::spell;

/// So narrow that whoever stands in the middle is always hit by one of the two.
#[spell(
    key = "double_latch",
    name = "Doppio scatto",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    delivery = fan(2, 8.0, 17.0, 0.45),
    is_arrow = true,
    targeting = Direction,
    range = 7.5,
    look = Arrow,
    steps = [hit(Shape::Unit, &[damage(70.0)])],
)]
pub struct DoubleLatch {}
