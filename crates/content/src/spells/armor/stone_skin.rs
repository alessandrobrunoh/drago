use drago_macros::spell;

#[spell(
    key = "stone_skin",
    name = "Pelle di pietra",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(Hardened)])],
)]
pub struct StoneSkin {}
