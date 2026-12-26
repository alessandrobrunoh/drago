use drago_macros::buff;

/// Weaker than `Hasted`, because it is for a whole group.
#[buff(key = "tailwind", name = "In scia", duration = 3.0, speed = 0.4)]
pub struct Tailwind {}
