use drago_macros::spell;

#[spell(
    key = "quarry",
    name = "Preda",
    cooldown = 22.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Unit(Hostile),
    range = 10.0,
    look = Rage,
    steps = [hit(Shape::Unit, &[inflict(Exposed.lasting(6.0))])],
)]
pub struct Quarry {}
