use drago_macros::spell;

#[spell(
    key = "counter_beat",
    name = "Controtempo",
    cooldown = 24.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Slash,
    even_while = [Control::Shove],
    steps = [hit(Shape::Unit, &[grant(Countering)])],
)]
pub struct CounterBeat {}
