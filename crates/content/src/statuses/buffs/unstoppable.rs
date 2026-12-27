use drago_macros::buff;

#[buff(
    key = "unstoppable",
    name = "Passo pesante",
    duration = 3.0,
    immune_to = [Control::Slow, Control::Shove],
)]
pub struct Unstoppable {}
