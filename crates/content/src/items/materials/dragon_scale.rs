use drago_macros::material;

/// Found only in the dragon's chest. It has no tier: the same scales make a
/// spear of any tier.
#[material(key = "dragon_scale", name = "Scaglia di drago", weight = 2.0)]
pub struct DragonScale {}
