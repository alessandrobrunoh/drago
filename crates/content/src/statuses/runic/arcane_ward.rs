use drago_macros::buff;

/// Who has it cannot be stunned until the shield is gone. How much it absorbs is
/// said by each spell.
#[buff(
    key = "arcane_ward",
    name = "Scudo arcano",
    duration = 4.0,
    shield = 160.0,
    immune_to = [Control::Stun],
)]
pub struct ArcaneWard {}
