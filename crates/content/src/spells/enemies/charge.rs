use drago_macros::spell;

#[spell(
    key = "charge",
    name = "Carica",
    cooldown = 14.0,
    cast_time = INSTANT,
    motion = dash(5.0, 0.25),
    stand = 0.1,
    mana = 20.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [first_touched(&[
        damage(70.0),
        inflict(Rooted.lasting(1.0)),
        to_caster(Hardened.lasting(2.0)),
    ])],
)]
pub struct Charge {}
