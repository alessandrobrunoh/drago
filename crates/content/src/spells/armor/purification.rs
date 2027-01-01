use drago_macros::spell;

/// It works while stunned: it is the way out of a stun, for a whole group.
#[spell(
    key = "purification",
    name = "Purificazione",
    cooldown = 25.0,
    cast_time = INSTANT,
    mana = 15.0,
    targeting = Caster,
    look = Light,
    even_while = [Control::Stun],
    steps = [hit(circle(3.0), &[cleanse()])],
)]
pub struct Purification {}
