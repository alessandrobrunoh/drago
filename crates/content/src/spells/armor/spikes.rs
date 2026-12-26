use drago_macros::spell;

#[spell(
    key = "spikes",
    name = "Spine",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Stone,
    steps = [hit(Shape::Unit, &[grant(Thorny)])],
)]
pub struct Spikes {}
