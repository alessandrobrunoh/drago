use drago_macros::spell;

/// Nothing that enemies do reaches who is rolling.
#[spell(
    key = "roll",
    name = "Capriola",
    cooldown = 20.0,
    cast_time = INSTANT,
    mana = 10.0,
    targeting = Direction,
    look = Slash,
    motion = dash(4.5, 0.5),
    steps = [
        hit(Shape::Unit, &[grant(Rolling)]),
        hit(Shape::Unit, &[grant(Swift)]).after(0.5),
    ],
)]
pub struct Roll {}
