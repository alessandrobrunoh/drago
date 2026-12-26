use drago_macros::spell;

#[spell(
    key = "riposte",
    name = "Rimando",
    cooldown = RHYTHM,
    cast_time = QUICK,
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [hit(cone(2.5, 90.0), &[
        damage(58.0),
        to_caster(Warded.shielding(20.0).lasting(1.5)),
    ])],
)]
pub struct Riposte {}
