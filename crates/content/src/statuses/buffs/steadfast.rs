use drago_macros::buff;

/// Inside the sanctuary.
#[buff(
    key = "steadfast",
    name = "Saldo",
    duration = 0.7,
    physical_defence = 0.1,
    magic_defence = 0.1,
    immune_to = [Control::Stun, Control::Shove],
)]
pub struct Steadfast {}
