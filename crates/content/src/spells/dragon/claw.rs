use drago_macros::spell;

#[spell(
    key = "claw",
    name = "Artiglio",
    cooldown = 1.6,
    // A little slower than the others: the dragon's claw must be seen coming.
    cast_time = 0.3,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(3.0, 60.0), &[damage(54.0)])],
)]
pub struct Claw {}
