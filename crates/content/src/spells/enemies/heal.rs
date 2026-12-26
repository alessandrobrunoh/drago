use drago_macros::spell;

#[spell(
    key = "heal",
    name = "Cura",
    cooldown = 10.0,
    cast_time = NORMAL,
    mana = 20.0,
    targeting = Unit(Allied),
    range = 7.0,
    look = Light,
    steps = [hit(Shape::Unit, &[heal(200.0)])],
)]
pub struct Heal {}
