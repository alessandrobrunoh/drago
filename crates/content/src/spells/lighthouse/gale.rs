use drago_macros::spell;

/// Little damage, but it throws people out of the light or into it.
#[spell(
    key = "gale",
    name = "Folata",
    cooldown = 14.0,
    cast_time = HEAVY,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Stone,
    steps = [hit(cone(7.0, 100.0), &[damage(40.0), push(4.0)])],
)]
pub struct Gale {}
