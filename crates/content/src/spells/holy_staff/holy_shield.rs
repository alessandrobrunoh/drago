use drago_macros::spell;

#[spell(
    key = "holy_shield",
    name = "Scudo sacro",
    cooldown = 10.0,
    cast_time = QUICK,
    mana = 25.0,
    targeting = Unit(Allied),
    range = 8.0,
    look = Light,
    steps = [hit(Shape::Unit, &[grant(Warded.shielding(130.0).lasting(6.0))])],
)]
pub struct HolyShield {}
