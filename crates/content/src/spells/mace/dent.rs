use drago_macros::spell;

/// `HeavyBlow` makes the enemy weaker, this one opens its armor to everybody.
/// It lasts just enough for who never stops striking.
#[spell(
    key = "dent",
    name = "Ammaccatura",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.5,
    look = Stone,
    threat = 200.0,
    steps = [hit(Shape::Unit, &[damage(48.0), inflict(Pierced.lasting(1.5))])],
)]
pub struct Dent {}
