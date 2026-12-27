use drago_macros::buff;

/// Inside the holy circle. It lasts a little more than a step of the circle.
#[buff(key = "blessed", name = "Benedetto", duration = 1.2, heal_taken = 0.2)]
pub struct Blessed {}
