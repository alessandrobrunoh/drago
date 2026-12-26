//! Order: control, damage over time, then the changes to the values.

use drago_macros::debuff;

#[debuff(key = "stunned", name = "Stordito", duration = 1.5, stun = true)]
pub struct Stunned {}

#[debuff(key = "knocked", name = "Travolto", duration = 1.0, stun = true)]
pub struct Knocked {}

#[debuff(key = "rooted", name = "Radici", duration = 2.0, root = true)]
pub struct Rooted {}

#[debuff(key = "silenced", name = "Silenzio", duration = 1.5, silence = true)]
pub struct Silenced {}

#[debuff(key = "taunted", name = "Provocato", duration = 3.0, taunt = true)]
pub struct Taunted {}

#[debuff(
    key = "burning",
    name = "Bruciatura",
    duration = 4.0,
    school = Magic,
    on_apply = [damage(5.0)],
    tick = [damage(6.0)],
    max_stacks = 3,
    cleansable = true,
)]
pub struct Burning {}

#[debuff(key = "wounded", name = "Ferita aperta", duration = 4.0, heal_taken = -0.4)]
pub struct Wounded {}

#[debuff(
    key = "pierced",
    name = "Difesa spezzata",
    duration = 5.0,
    physical_defence = -0.5,
    magic_defence = -0.5,
    // Without this it would do nothing to who wears little.
    taken = 0.15,
)]
pub struct Pierced {}

#[debuff(
    key = "weakened",
    name = "Indebolito",
    duration = 2.5,
    dealt = -0.15,
    speed = -0.25,
)]
pub struct Weakened {}

#[debuff(key = "hampered", name = "Rallentato", duration = 2.0, speed = -0.3)]
pub struct Hampered {}

#[debuff(key = "chilled", name = "Gelato", duration = 3.0, speed = -0.4)]
pub struct Chilled {}

#[debuff(key = "exposed", name = "Scoperto", duration = 5.0, taken = 0.2)]
pub struct Exposed {}

#[debuff(key = "cursed", name = "Maledetto", duration = 5.0, taken = 0.2)]
pub struct Cursed {}

#[debuff(key = "staggered", name = "Sbilanciato", duration = 2.5, speed = -0.35)]
pub struct Staggered {}

/// The Faceless has just lost the face it had stolen.
#[debuff(
    key = "unmasked",
    name = "Smascherato",
    duration = 4.0,
    taken = 0.4,
    speed = -0.3,
    cleansable = false
)]
pub struct Unmasked {}

#[debuff(key = "terrified", name = "Atterrito", duration = 6.0, taken = 0.25)]
pub struct Terrified {}

#[debuff(key = "blinded", name = "Accecato", duration = 3.0, dealt = -0.4)]
pub struct Blinded {}

// Ambush.
#[debuff(
    key = "bleeding",
    name = "Sanguinante",
    duration = 4.0,
    school = Physical,
    tick = [damage(5.0)],
    max_stacks = 3,
)]
pub struct Bleeding {}
