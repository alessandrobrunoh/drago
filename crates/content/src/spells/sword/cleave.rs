use drago_macros::spell;

#[spell(
    key = "cleave",
    name = "Fendente verticale",
    cooldown = 10.0,
    cast_time = NORMAL,
    mana = 15.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(line(4.0, 1.2), &[damage(130.0), inflict(Stunned)])],
)]
pub struct Cleave {}
