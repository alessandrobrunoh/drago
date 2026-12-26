use drago_macros::spell;

/// It works only on who is moved by the game.
#[spell(
    key = "taunt",
    name = "Provocazione",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 15.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(circle(6.0), &[inflict(Taunted)])],
)]
pub struct Taunt {}
