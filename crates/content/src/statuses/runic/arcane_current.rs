use drago_macros::buff;

/// For the allies in the corridor. It lasts a little longer than the time
/// between two pulses, so it ends soon after one leaves.
#[buff(
    key = "arcane_current",
    name = "Corrente",
    duration = 1.2,
    speed = 0.35,
    attack_speed = 0.25
)]
pub struct ArcaneCurrent {}
