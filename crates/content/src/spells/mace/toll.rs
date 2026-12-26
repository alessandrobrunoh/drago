use drago_macros::spell;

#[spell(
    key = "toll",
    name = "Rintocco",
    cooldown = 42.0,
    cast_time = HEAVY,
    mana = 50.0,
    school = Physical,
    targeting = Caster,
    look = Stone,
    steps = [
        hit(circle(4.0), &[damage(85.0), inflict(Hampered)]),
        hit(circle(4.0), &[damage(85.0), inflict(Silenced)]).after(0.7),
        hit(circle(4.0), &[damage(85.0), inflict(Stunned.lasting(1.2))]).after(1.4),
    ],
)]
pub struct Toll {}
