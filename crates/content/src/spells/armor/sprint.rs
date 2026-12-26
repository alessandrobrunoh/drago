use drago_macros::spell;

#[spell(
    key = "sprint",
    name = "Scatto",
    cooldown = 15.0,
    cast_time = INSTANT,
    mana = 10.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(Shape::Unit, &[grant(Hasted)])],
)]
pub struct Sprint {}
