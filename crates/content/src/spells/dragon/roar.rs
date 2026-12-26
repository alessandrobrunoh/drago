use drago_macros::spell;

#[spell(
    key = "roar",
    name = "Ruggito",
    cooldown = 20.0,
    cast_time = HEAVY,
    mana = 20.0,
    targeting = Caster,
    look = Rage,
    steps = [hit(circle(10.0), &[inflict(Terrified)])],
)]
pub struct Roar {}
