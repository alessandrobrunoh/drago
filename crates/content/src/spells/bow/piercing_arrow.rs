use drago_macros::spell;

#[spell(
    key = "piercing_arrow",
    name = "Freccia perforante",
    cooldown = 25.0,
    cast_time = NORMAL,
    mana = 35.0,
    targeting = Direction,
    look = Arrow,
    steps = [hit(line(10.0, 1.0), &[damage(280.0), inflict(Exposed)])],
)]
pub struct PiercingArrow {}
