use drago_macros::spell;

#[spell(
    key = "explosive_arrows",
    name = "Frecce esplosive",
    cooldown = 20.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Fire,
    steps = [hit(Shape::Unit, &[grant(Explosive)])],
)]
pub struct ExplosiveArrows {}
