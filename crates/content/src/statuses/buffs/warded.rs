use drago_macros::buff;

/// How much it absorbs is said by each spell.
#[buff(key = "warded", name = "Scudo", duration = 5.0, shield = 100.0)]
pub struct Warded {}
