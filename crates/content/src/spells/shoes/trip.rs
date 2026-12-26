use drago_macros::spell;

#[spell(
    key = "trip",
    name = "Sgambetto",
    cooldown = 16.0,
    cast_time = INSTANT,
    mana = 15.0,
    targeting = Unit(Hostile),
    range = 2.5,
    look = Slash,
    steps = [hit(Shape::Unit, &[inflict(Rooted.lasting(1.2))])],
)]
pub struct Trip {}
