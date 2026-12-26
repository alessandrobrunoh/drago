use drago_macros::spell;

#[spell(
    key = "headbutt",
    name = "Testata",
    cooldown = 16.0,
    cast_time = INSTANT,
    mana = 15.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.0,
    look = Stone,
    steps = [hit(Shape::Unit, &[damage(40.0), inflict(Stunned.lasting(0.8))])],
)]
pub struct Headbutt {}
