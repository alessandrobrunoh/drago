use drago_macros::spell;

#[spell(
    key = "iron_voice",
    name = "Voce di ferro",
    cooldown = 18.0,
    cast_time = INSTANT,
    mana = 25.0,
    targeting = Caster,
    look = Stone,
    steps = [hit(circle(5.0), &[grant(Ironclad)])],
)]
pub struct IronVoice {}
