use drago_macros::buff;

/// Nothing takes the control away. Slows still work.
#[buff(
    key = "lucid",
    name = "Lucido",
    duration = 1.5,
    immune_to = [Control::Stun, Control::Root, Control::Silence, Control::Shove],
)]
pub struct Lucid {}
