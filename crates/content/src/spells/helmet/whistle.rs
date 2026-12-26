use drago_macros::spell;

#[spell(
    key = "whistle",
    name = "Fischio",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 15.0,
    targeting = Unit(Allied),
    range = 10.0,
    look = Arrow,
    steps = [hit(Shape::Unit, &[grant(Hasted), grant(Called)])],
)]
pub struct Whistle {}
