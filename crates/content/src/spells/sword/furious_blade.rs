use drago_macros::spell;

#[spell(
    key = "furious_blade",
    name = "Lama furiosa",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 35.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(Shape::Unit, &[grant(Furious)])],
)]
pub struct FuriousBlade {}
