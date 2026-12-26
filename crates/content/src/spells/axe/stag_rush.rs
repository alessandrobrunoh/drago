use drago_macros::spell;

#[spell(
    key = "stag_rush",
    name = "Carica del cervo",
    cooldown = 30.0,
    cast_time = INSTANT,
    motion = dash(7.0, 0.35),
    stand = 0.1,
    mana = 50.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [first_touched(&[damage(190.0), push(3.0)])],
)]
pub struct StagRush {}
