use drago_macros::spell;

#[spell(
    key = "forging",
    name = "Forgiatura",
    cooldown = 38.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Physical,
    targeting = Caster,
    look = Stone,
    steps = [hit(circle(4.0), &[damage(200.0), grant(Hardened)])],
)]
pub struct Forging {}
