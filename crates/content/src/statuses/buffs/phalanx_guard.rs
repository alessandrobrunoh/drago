use drago_macros::buff;

/// Close to someone who holds the phalanx. Three of them count at most, one
/// stack each, and a stack goes away a little after its author stops.
#[buff(
    key = "phalanx_guard",
    name = "Falange",
    duration = 0.7,
    physical_defence = 0.3,
    magic_defence = 0.3,
    max_stacks = 3,
    stacks_apart = true
)]
pub struct PhalanxGuard {}
