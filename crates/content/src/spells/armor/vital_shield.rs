use drago_macros::spell;

#[spell(
    key = "vital_shield",
    name = "Scudo vitale",
    cooldown = 30.0,
    cast_time = INSTANT,
    mana = 15.0,
    targeting = Caster,
    look = Light,
    steps = [hit(Shape::Unit, &[grant(HalfShield)])],
)]
pub struct VitalShield {}
