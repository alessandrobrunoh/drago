use drago_macros::spell;

#[spell(
    key = "tailwind",
    name = "Scia",
    cooldown = 22.0,
    cast_time = INSTANT,
    mana = 20.0,
    targeting = Caster,
    look = Frost,
    max_targets = 10,
    steps = [hit(circle(6.0), &[grant(Tailwind)])],
)]
pub struct Tailwind {}
