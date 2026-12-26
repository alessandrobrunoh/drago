use drago_macros::spell;

#[spell(
    key = "adrenaline",
    name = "Adrenalina",
    cooldown = 22.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(Shape::Unit, &[grant(Thrilled)])],
)]
pub struct Adrenaline {}
