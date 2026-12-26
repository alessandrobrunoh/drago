use drago_macros::spell;

#[spell(
    key = "miracle",
    name = "Miracolo",
    cooldown = 35.0,
    cast_time = SLOW,
    mana = 60.0,
    targeting = Caster,
    look = Light,
    // First the debuffs, because some of them weaken the healing.
    steps = [hit(circle(7.0), &[cleanse(), heal(300.0)])],
)]
pub struct Miracle {}
