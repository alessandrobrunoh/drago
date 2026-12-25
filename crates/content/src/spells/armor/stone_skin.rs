use drago_macros::spell;

#[spell(
    key = "stone_skin",
    name = "Pelle di pietra",
    cooldown = 25.0,
    cast_time = INSTANT,
    targeting = Caster,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(Hardened)])],
)]
pub struct StoneSkin {}
