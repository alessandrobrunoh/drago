use drago_macros::buff;

#[buff(
    key = "regenerating",
    name = "Rigenerazione",
    duration = 5.0,
    tick = [heal(25.0)],
)]
pub struct Regenerating {}
