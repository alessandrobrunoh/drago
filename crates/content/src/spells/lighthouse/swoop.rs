use drago_macros::spell;

/// Straight, after a long warning: one step to the side is enough.
#[spell(
    key = "swoop",
    name = "Picchiata",
    cooldown = 7.0,
    cast_time = 0.9,
    motion = dash(6.5, 0.45),
    mana = 0.0,
    school = Physical,
    targeting = Direction,
    look = Slash,
    steps = [first_touched(&[damage(120.0), inflict(Knocked)])],
)]
pub struct Swoop {}
