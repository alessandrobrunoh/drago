use drago_macros::spell;

/// The last thing a bloat does: see `dungeons/dead_dragon.rs` in the rules.
#[spell(
    key = "rupture",
    name = "Scoppio",
    cooldown = 30.0,
    cast_time = 1.5,
    interruptible = false,
    mana = 0.0,
    school = Magic,
    targeting = Caster,
    look = Fire,
    steps = [hit(circle(2.8), &[damage(260.0), inflict(Burning), push(2.0)])],
)]
pub struct Rupture {}
