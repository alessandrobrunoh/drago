use drago_macros::spell;

#[spell(
    key = "tail_sweep",
    name = "Colpo di coda",
    cooldown = 12.0,
    cast_time = HEAVY,
    mana = 20.0,
    school = Physical,
    targeting = Caster,
    look = Stone,
    steps = [hit(circle(4.0), &[damage(260.0), inflict(Knocked)]).after(0.8)],
)]
pub struct TailSweep {}
