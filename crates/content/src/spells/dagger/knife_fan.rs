use drago_macros::spell;

#[spell(
    key = "knife_fan",
    name = "Ventaglio",
    cooldown = 12.0,
    cast_time = QUICK,
    mana = 25.0,
    school = Physical,
    delivery = fan(5, 70.0, 14.0, 0.4),
    targeting = Direction,
    range = 6.0,
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(130.0)])],
)]
pub struct KnifeFan {}
