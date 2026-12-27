//! Order: those of the weapons, then helmet, armor and shoes, then the dragon.

use drago_macros::buff;

#[buff(
    key = "furious",
    name = "Lama furiosa",
    duration = 8.0,
    dealt = 0.5,
    attack_speed = 0.5
)]
pub struct Furious {}

#[buff(
    key = "explosive",
    name = "Frecce esplosive",
    duration = 6.0,
    arrow_burst = ArrowBurst { radius: 3.0, bonus: 0.2, share: 0.6 },
)]
pub struct Explosive {}

#[buff(
    key = "nimble",
    name = "Mano veloce",
    duration = 5.0,
    attack_speed = 1.0
)]
pub struct Nimble {}

/// Inside the holy circle. It lasts a little more than a step of the circle.
#[buff(key = "blessed", name = "Benedetto", duration = 1.2, heal_taken = 0.2)]
pub struct Blessed {}

/// How much it absorbs is said by each spell.
#[buff(key = "warded", name = "Scudo", duration = 5.0, shield = 100.0)]
pub struct Warded {}

#[buff(key = "enraged", name = "Furia", duration = 6.0, dealt = 0.25)]
pub struct Enraged {}

/// Inside the protection circle.
#[buff(
    key = "guarded",
    name = "Protetto",
    duration = 0.7,
    physical_defence = 0.4,
    magic_defence = 0.4,
    immune_to = [Control::Shove],
)]
pub struct Guarded {}

#[buff(key = "hardened", name = "Pietra", duration = 4.0, taken = -0.4)]
pub struct Hardened {}

#[buff(key = "thorny", name = "Spine", duration = 5.0, reflect = 0.3)]
pub struct Thorny {}

#[buff(
    key = "bloodthirsty",
    name = "Sete di sangue",
    duration = 6.0,
    lifesteal = 0.2
)]
pub struct Bloodthirsty {}

#[buff(
    key = "thrilled",
    name = "Adrenalina",
    duration = 6.0,
    attack_speed = 0.6
)]
pub struct Thrilled {}

#[buff(
    key = "regenerating",
    name = "Rigenerazione",
    duration = 5.0,
    tick = [heal(25.0)],
)]
pub struct Regenerating {}

#[buff(key = "hasted", name = "Rapido", duration = 3.0, speed = 0.6)]
pub struct Hasted {}

/// Weaker than [`Hasted`], because it is for a whole group.
#[buff(key = "tailwind", name = "In scia", duration = 3.0, speed = 0.4)]
pub struct Tailwind {}

#[buff(
    key = "unstoppable",
    name = "Passo pesante",
    duration = 5.0,
    immune_to = [Control::Slow, Control::Shove],
)]
pub struct Unstoppable {}

#[buff(key = "scaled", name = "Scaglie", duration = 5.0, taken = -0.3)]
pub struct Scaled {}

// Steel.

/// Shorter than [`Thorny`] and stronger, for who can tell when the blow comes.
#[buff(
    key = "parrying",
    name = "Guardia",
    duration = 2.5,
    reflect = 0.5,
    immune_to = [Control::Shove],
)]
pub struct Parrying {}

#[buff(
    key = "feverish",
    name = "Febbre",
    duration = 6.0,
    dealt = 0.3,
    taken = 0.15
)]
pub struct Feverish {}

// Weight.

/// Weaker than [`Guarded`], but it goes wherever the allies go.
#[buff(
    key = "ironclad",
    name = "Voce di ferro",
    duration = 5.0,
    physical_defence = 0.3,
    magic_defence = 0.3
)]
pub struct Ironclad {}

// Tailor.
#[buff(
    key = "kindled",
    name = "Mente accesa",
    duration = 6.0,
    dealt = 0.2,
    heal_dealt = 0.2
)]
pub struct Kindled {}

/// Nothing takes the control away. Slows still work.
#[buff(
    key = "lucid",
    name = "Lucido",
    duration = 1.5,
    immune_to = [Control::Stun, Control::Root, Control::Silence, Control::Shove],
)]
pub struct Lucid {}

/// Who hears the whistle runs as if nothing slowed it down.
#[buff(
    key = "called",
    name = "Richiamato",
    duration = 3.0,
    immune_to = [Control::Slow],
)]
pub struct Called {}

/// Inside the chrysalis. It lasts a little more than one of its beats, and is as
/// strong as the rules allow.
#[buff(key = "enclosed", name = "Crisalide", duration = 0.7, taken = -0.75)]
pub struct Enclosed {}

#[buff(
    key = "runic",
    name = "Fodera di rune",
    duration = 4.0,
    magic_defence = 0.8
)]
pub struct Runic {}

// Armorer.

/// The slow is the weight of who wears it: nothing removes it alone.
#[buff(
    key = "visored",
    name = "Visiera calata",
    duration = 3.0,
    speed = -0.25,
    immune_to = [Control::Stun, Control::Silence],
)]
pub struct Visored {}

// What is used.

/// An hour of play.
#[buff(
    key = "renowned",
    name = "Fama dell'eroe",
    duration = 3600.0,
    fame = 0.5,
    cleansable = false,
    persist_death = true
)]
pub struct Renowned {}
