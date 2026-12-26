use drago_macros::spell;

/// It takes whoever is close enough to hurt its caster, and nobody can walk out
/// of it in time: a group needs somebody who heals.
#[spell(
    key = "roar",
    name = "Ruggito",
    cooldown = 10.0,
    cast_time = HEAVY,
    mana = 20.0,
    school = Magic,
    targeting = Caster,
    look = Rage,
    steps = [hit(circle(12.0), &[damage(200.0), inflict(Terrified)])],
)]
pub struct Roar {}
