use drago_macros::spell;

#[spell(
    key = "tail_sweep",
    name = "Colpo di coda",
    cooldown = 12.0,
    cast_time = HEAVY,
    targeting = Caster,
    look = Stone,
    steps = [hit(circle(4.0), &[damage(150.0), inflict(Knocked)]).after(0.8)],
)]
pub struct TailSweep {}
