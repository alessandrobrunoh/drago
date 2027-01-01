use drago_macros::spell;

#[spell(
    key = "thrust",
    name = "Affondo",
    cooldown = ENEMY_RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Unit(Hostile),
    range = 2.5,
    look = Slash,
    steps = [hit(Shape::Unit, &[damage(95.0), inflict(Wounded)])],
)]
pub struct Thrust {}
