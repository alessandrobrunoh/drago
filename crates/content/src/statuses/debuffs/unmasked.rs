use drago_macros::debuff;

/// The Faceless has just lost the face it had stolen.
#[debuff(
    key = "unmasked",
    name = "Smascherato",
    duration = 4.0,
    taken = 0.4,
    speed = -0.3,
    cleansable = false
)]
pub struct Unmasked {}
