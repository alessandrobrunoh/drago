use drago_macros::buff;

/// Inside the protection circle.
#[buff(
    key = "guarded",
    name = "Protetto",
    duration = 0.7,
    physical_defence = 0.4,
    magic_defence = 0.4,
    immune_to = [Control::Shove],
)]
pub struct Guarded {}
