use drago_macros::buff;

/// Weaker than `Guarded`, but it goes wherever the allies go.
#[buff(
    key = "ironclad",
    name = "Voce di ferro",
    duration = 5.0,
    physical_defence = 0.3,
    magic_defence = 0.3
)]
pub struct Ironclad {}
