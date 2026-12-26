use drago_macros::spell;

#[spell(
    key = "standard",
    name = "Stendardo",
    cooldown = 32.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Physical,
    targeting = Ground,
    range = 6.0,
    look = Rage,
    steps = [hit(circle(4.0), &[damage(230.0), grant(Enraged)])],
)]
pub struct Standard {}
