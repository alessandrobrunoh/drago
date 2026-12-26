use drago_macros::buff;

/// Who hears the whistle runs as if nothing slowed it down.
#[buff(
    key = "called",
    name = "Richiamato",
    duration = 3.0,
    immune_to = [Control::Slow],
)]
pub struct Called {}
