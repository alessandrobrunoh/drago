use drago_macros::spell;

#[spell(
    key = "earthquake",
    name = "Terremoto",
    cooldown = 35.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Physical,
    targeting = Caster,
    look = Stone,
    steps = [hit(circle(5.0), &[damage(160.0), inflict(Stunned.lasting(1.8))])],
)]
pub struct Earthquake {}
