use drago_macros::debuff;

/// Inside the daunting aura. It lasts a little more than one of its pulses, and
/// two auras do not add up.
#[debuff(
    key = "cowed",
    name = "Intimorito",
    duration = 0.7,
    dealt = -0.5,
    cleansable = false
)]
pub struct Cowed {}
