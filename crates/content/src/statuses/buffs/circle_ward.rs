use drago_macros::buff;

/// The immunity given by the protection circle, which cannot go on forever by
/// passing from one circle to the next.
#[buff(
    key = "circle_ward",
    name = "Immune",
    duration = 0.7,
    immune_to = [
        Control::Stun,
        Control::Root,
        Control::Silence,
        Control::Shove,
        Control::Slow
    ],
    longest = 5.0,
    immunity = 15.0,
)]
pub struct CircleWard {}
