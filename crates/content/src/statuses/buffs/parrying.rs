use drago_macros::buff;

/// Shorter than `Thorny` and stronger, for who can tell when the blow comes.
#[buff(
    key = "parrying",
    name = "Guardia",
    duration = 2.5,
    reflect = 0.5,
    immune_to = [Control::Shove],
)]
pub struct Parrying {}
