use drago_macros::spell;

#[spell(
    key = "twin_cut",
    name = "Doppio taglio",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = repeat::<2>(0.12, cone(2.0, 80.0), &[damage(40.0)]),
)]
pub struct TwinCut {}
