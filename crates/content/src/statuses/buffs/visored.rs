use drago_macros::buff;

/// The slow is the weight of who wears it: nothing removes it alone.
#[buff(
    key = "visored",
    name = "Visiera calata",
    duration = 3.0,
    speed = -0.25,
    immune_to = [Control::Stun, Control::Silence],
)]
pub struct Visored {}
