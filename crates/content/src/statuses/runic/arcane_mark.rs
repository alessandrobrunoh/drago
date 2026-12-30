use drago_macros::debuff;

/// One on each target, however many people cast it: it is for the whole group to
/// strike, not for the supports to pile up.
#[debuff(
    key = "arcane_mark",
    name = "Marchio arcano",
    duration = 4.0,
    taken = 0.08
)]
pub struct ArcaneMark {}
