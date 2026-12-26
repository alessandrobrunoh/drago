use drago_macros::spell;

#[spell(
    key = "swarm",
    name = "Sciame",
    cooldown = 30.0,
    cast_time = QUICK,
    mana = 50.0,
    school = Magic,
    targeting = Caster,
    look = Leaf,
    steps = repeat::<8>(0.5, circle(2.8), &[damage(46.0), inflict(Hampered.lasting(0.7))]),
)]
pub struct Swarm {}
