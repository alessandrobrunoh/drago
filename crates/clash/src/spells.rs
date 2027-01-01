//! What each spell is for, with the rune it is cast with: the same spell heals
//! with one and bombs with another. The callers read it to know who is ready,
//! the fighters to choose what to cast: a new ability is a new row here.

use drago_rules::{combat::spells::SpellId, items::catalog::Rune};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Opens a fight: stuns or silences many at once.
    Engage,
    /// Keeps who was caught from answering.
    Control,
    /// Damage on a clump.
    Bomb,
    /// Damage from the edge of reach.
    Poke,
    /// Protects the friends around.
    TeamDefence,
    /// Protects who casts it.
    SelfDefence,
    Heal,
    /// Gets there, or away.
    Mobility,
    /// Takes the buffs of a clump away: of who is about to come in, or of those
    /// who cast and heal. The caller says who throws it.
    Disrupt,
    /// Makes the friends who are about to strike stronger.
    Empower,
}

/// Where the spell is aimed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// The point that matters: the clap, the enemy, the hurt. A spell on one
    /// person takes who stands there.
    Point,
    /// Who casts it.
    Myself,
}

pub struct Entry {
    pub spell: SpellId,
    pub purpose: Purpose,
    /// Runes with which the spell has this purpose. Empty for any, or none.
    runes: &'static [Rune],
    pub at: At,
    /// Tiles from who casts to the point beyond which it is of no use.
    pub reach: f32,
}

impl Entry {
    /// Whether the spell is for this with the rune of the weapon.
    pub fn is_with(&self, rune: Option<Rune>) -> bool {
        self.runes.is_empty() || rune.is_some_and(|rune| self.runes.contains(&rune))
    }
}

const fn row(
    spell: SpellId,
    purpose: Purpose,
    runes: &'static [Rune],
    at: At,
    reach: f32,
) -> Entry {
    Entry {
        spell,
        purpose,
        runes,
        at,
        reach,
    }
}

/// The area that defends who stands in it. Everybody wears it, so the caller of
/// the defence says who opens it: two on the same clap are one wasted.
pub const BUBBLE: SpellId = SpellId::Bubble;

const ANY: &[Rune] = &[];
const FIRE: &[Rune] = &[Rune::Fire];
const STONE: &[Rune] = &[Rune::Stone];
const HOLY: &[Rune] = &[Rune::Holy];
const ARCANE: &[Rune] = &[Rune::Arcane];
/// Those that make the orb look for an enemy.
const NOT_HOLY: &[Rune] = &[Rune::Fire, Rune::Stone, Rune::Arcane];
const WARLIKE: &[Rune] = &[Rune::Fire, Rune::Stone];

/// Within a purpose, the first that can be cast is chosen.
pub const TABLE: &[Entry] = {
    use At::{Myself, Point};
    use Purpose as P;
    use SpellId as S;
    &[
        row(S::RunicHush, P::Engage, WARLIKE, Point, 4.5),
        row(S::RunicMeteor, P::Engage, STONE, Point, 8.5),
        row(S::RunicSkyArrow, P::Engage, STONE, Point, 8.5),
        row(S::RunicOverhead, P::Control, STONE, Point, 3.6),
        row(S::RunicSkyArrow, P::Control, STONE, Point, 8.5),
        row(S::RunicDance, P::Control, STONE, Point, 5.0),
        row(S::RunicFireArt, P::Control, STONE, Point, 8.5),
        // The slow and heavy ones first.
        row(S::RunicMeteor, P::Bomb, FIRE, Point, 8.5),
        row(S::RunicDemonArrow, P::Bomb, FIRE, Point, 10.0),
        row(S::RunicHush, P::Bomb, FIRE, Point, 4.5),
        row(S::RunicSkyArrow, P::Bomb, FIRE, Point, 8.5),
        row(S::RunicOverhead, P::Bomb, FIRE, Point, 3.6),
        row(S::RunicDance, P::Bomb, FIRE, Point, 5.0),
        row(S::RunicFireArt, P::Bomb, FIRE, Point, 8.5),
        // It rises just in front of who casts it.
        row(S::RunicBarrier, P::Bomb, FIRE, Point, 2.5),
        row(S::RunicCircle, P::Bomb, FIRE, Point, 7.5),
        row(S::RunicFan, P::Bomb, FIRE, Point, 6.5),
        row(S::RunicSpin, P::Bomb, FIRE, Myself, 2.8),
        row(S::RunicArrow, P::Poke, ANY, Point, 8.5),
        row(S::RunicOrb, P::Poke, NOT_HOLY, Point, 8.0),
        row(S::RunicFan, P::Poke, ANY, Point, 6.5),
        row(S::RunicCircle, P::Poke, WARLIKE, Point, 7.5),
        row(S::RunicCircle, P::TeamDefence, ARCANE, Point, 7.5),
        row(S::RunicSkyArrow, P::TeamDefence, ARCANE, Point, 8.5),
        row(S::RunicOverhead, P::TeamDefence, ARCANE, Myself, 3.0),
        row(S::RunicDance, P::TeamDefence, ARCANE, Point, 4.0),
        row(S::RunicBarrier, P::TeamDefence, ARCANE, Point, 2.5),
        row(S::RunicMeteor, P::TeamDefence, ARCANE, Point, 8.5),
        row(S::RunicBarrier, P::TeamDefence, STONE, Point, 3.0),
        row(S::Purification, P::TeamDefence, ANY, Myself, 2.5),
        row(S::VitalShield, P::SelfDefence, ANY, Myself, 99.0),
        row(S::RunicCircle, P::Heal, HOLY, Point, 7.5),
        row(S::RunicSkyArrow, P::Heal, HOLY, Point, 8.5),
        row(S::RunicFireArt, P::Heal, HOLY, Point, 8.5),
        row(S::RunicBarrier, P::Heal, HOLY, Point, 2.5),
        row(S::RunicOverhead, P::Heal, HOLY, Myself, 3.0),
        row(S::RunicDance, P::Heal, HOLY, Point, 4.0),
        row(S::RunicMeteor, P::Heal, HOLY, Point, 8.5),
        row(S::RunicHush, P::Heal, HOLY, Myself, 4.0),
        row(S::RunicDemonArrow, P::Heal, HOLY, Point, 10.0),
        row(S::Rush, P::Mobility, ANY, Myself, 14.0),
        row(S::Roll, P::Mobility, ANY, Point, 6.0),
        row(S::RunicDance, P::Mobility, STONE, Point, 6.0),
        row(S::RunicHush, P::Disrupt, ARCANE, Point, 4.5),
        row(S::RunicDemonArrow, P::Disrupt, ARCANE, Point, 10.0),
        row(S::RunicFireArt, P::Empower, ARCANE, Point, 8.5),
        row(S::RunicDance, P::Empower, ARCANE, Point, 4.0),
        row(S::RunicBarrier, P::Empower, ARCANE, Point, 2.5),
    ]
};

/// The spells for this, among those that the rune of the weapon makes so.
pub fn for_purpose(purpose: Purpose, rune: Option<Rune>) -> impl Iterator<Item = &'static Entry> {
    TABLE
        .iter()
        .filter(move |entry| entry.purpose == purpose && entry.is_with(rune))
}

/// Whether a spell is for this with the rune of the weapon.
pub fn is_for(spell: SpellId, purpose: Purpose, rune: Option<Rune>) -> bool {
    for_purpose(purpose, rune).any(|entry| entry.spell == spell)
}
