//! What each spell is for, with the rune it is cast with: the same spell heals
//! with one and bombs with another. The callers read it to know who is ready,
//! the fighters to choose what to cast: a new ability is a new row here.

use drago_rules::{combat::spells::SpellId, items::catalog::Rune};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Purpose {
    /// Opens a fight: pulls or holds many at once.
    Engage,
    /// Keeps who was caught from answering.
    Control,
    /// Damage on a clump.
    Bomb,
    /// Damage from the edge of reach.
    Poke,
    /// Protects the friends around.
    TeamDefence,
    /// An area that defends who stands in it: the caller of the defence says
    /// who lays it.
    Zone,
    /// Protects who casts it.
    SelfDefence,
    /// Leaves the fight for a moment, only when about to fall.
    LastResort,
    Heal,
    /// Gets there, or away.
    Mobility,
    /// Silences a clump and takes its buffs away: on who is about to come in, or
    /// on those who cast and heal. The caller says who throws it.
    Disrupt,
    /// A strip that hurries the friends and slows the enemies. The caller says
    /// who lays it.
    Corridor,
    /// Takes the buffs away from who is in a fight.
    Purge,
    /// Makes the friends who are about to strike stronger.
    Empower,
}

/// Where the spell is aimed, and what has to be there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// The point that matters: the clap, the enemy, the hurt.
    Point,
    /// The point that matters, for a jump that always goes as far: of no use
    /// from too close.
    Landing,
    /// Who casts it.
    Myself,
    /// The most hurt friend near the point.
    Friend,
    /// Who casts it, once the enemies are around.
    Foes,
    /// Who casts it, once the friends to protect are around.
    Friends,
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

const ANY: &[Rune] = &[];
const FIRE: &[Rune] = &[Rune::Fire];
const STONE: &[Rune] = &[Rune::Stone];
const HOLY: &[Rune] = &[Rune::Holy];
const ARCANE: &[Rune] = &[Rune::Arcane];
/// With the arcane one they do something else.
const NOT_ARCANE: &[Rune] = &[Rune::Fire, Rune::Stone, Rune::Holy];

/// Within a purpose, the first that can be cast is chosen.
pub const TABLE: &[Entry] = {
    use At::{Foes, Friend, Friends, Landing, Myself, Point};
    use Purpose as P;
    use SpellId as S;
    &[
        row(S::RunicGrip, P::Engage, STONE, Point, 6.8),
        row(
            S::RunicTidalPull,
            P::Engage,
            &[Rune::Stone, Rune::Fire],
            Point,
            4.2,
        ),
        row(S::BattleRoar, P::Control, ANY, Myself, 3.8),
        row(S::Taunt, P::Control, ANY, Myself, 3.8),
        row(S::RunicGrip, P::Control, STONE, Point, 6.8),
        row(S::RunicCataclysm, P::Control, STONE, Point, 6.0),
        // The slow and heavy ones first.
        row(S::RunicSkyRain, P::Bomb, FIRE, Point, 7.8),
        row(S::RunicCataclysm, P::Bomb, FIRE, Point, 6.0),
        row(S::RunicGrip, P::Bomb, FIRE, Point, 6.8),
        row(S::RunicDragonArrow, P::Bomb, FIRE, Point, 8.5),
        row(S::RunicDance, P::Bomb, FIRE, Point, 6.0),
        row(S::RunicTidalPull, P::Bomb, FIRE, Point, 4.2),
        row(S::RunicWave, P::Bomb, FIRE, Point, 4.5),
        row(S::RunicOverhead, P::Bomb, FIRE, Point, 3.5),
        row(S::RunicFan, P::Bomb, FIRE, Point, 6.0),
        row(S::RunicCircle, P::Bomb, FIRE, Point, 7.0),
        row(S::RunicArrow, P::Poke, ANY, Point, 8.5),
        row(S::RunicOrb, P::Poke, ANY, Point, 8.5),
        row(S::ProtectionCircle, P::TeamDefence, ANY, Point, 5.0),
        row(S::Barrier, P::TeamDefence, ANY, Myself, 4.5),
        row(S::RunicBarrier, P::TeamDefence, NOT_ARCANE, Point, 5.0),
        // It shields who touches it, so it has to rise among them.
        row(S::RunicBarrier, P::TeamDefence, ARCANE, Point, 2.5),
        row(S::RunicLeap, P::TeamDefence, ARCANE, Landing, 6.8),
        row(S::Bulwark, P::TeamDefence, ANY, Friend, 7.0),
        row(S::Purity, P::TeamDefence, ANY, Myself, 5.5),
        row(S::DauntingAura, P::Zone, ANY, Foes, 3.5),
        row(S::HallowedGround, P::Zone, ANY, Friends, 3.5),
        row(S::Phalanx, P::Zone, ANY, Friends, 3.5),
        row(S::RunicSanctuary, P::Zone, ANY, Point, 7.0),
        row(S::StoneSkin, P::SelfDefence, ANY, Myself, 99.0),
        row(S::ShieldWall, P::SelfDefence, ANY, Myself, 99.0),
        row(S::HeavyStep, P::SelfDefence, ANY, Myself, 99.0),
        row(S::PatchUp, P::SelfDefence, ANY, Myself, 99.0),
        row(S::IceBlock, P::LastResort, ANY, Myself, 99.0),
        row(S::LifeThread, P::Heal, ANY, Myself, 6.0),
        row(S::RunicCircle, P::Heal, HOLY, Point, 7.0),
        row(S::RunicCataclysm, P::Heal, HOLY, Point, 6.0),
        row(S::RunicGrip, P::Heal, HOLY, Point, 7.0),
        row(S::Charge, P::Mobility, ANY, Point, 9.0),
        row(S::RunicFlank, P::Mobility, ANY, Point, 6.0),
        row(S::RunicLeap, P::Mobility, NOT_ARCANE, Point, 6.0),
        row(S::RunicThrust, P::Mobility, ANY, Point, 4.5),
        row(S::RunicGrip, P::Disrupt, ARCANE, Point, 6.8),
        row(S::RunicTidalPull, P::Disrupt, ARCANE, Point, 4.2),
        row(S::RunicCataclysm, P::Corridor, ARCANE, Point, 5.0),
        row(S::RunicWave, P::Purge, ARCANE, Point, 5.0),
        row(S::RunicDragonArrow, P::Purge, ARCANE, Point, 8.5),
        row(S::RunicCircle, P::Empower, ARCANE, Point, 7.0),
    ]
};

/// The spells for this, among those that the rune of the weapon makes so.
pub fn for_purpose(purpose: Purpose, rune: Option<Rune>) -> impl Iterator<Item = &'static Entry> {
    TABLE
        .iter()
        .filter(move |entry| entry.purpose == purpose && entry.is_with(rune))
}

/// The row of an area that defends, which is the same with every rune.
pub fn zone(spell: SpellId) -> Option<&'static Entry> {
    TABLE
        .iter()
        .find(|entry| entry.purpose == Purpose::Zone && entry.spell == spell)
}
