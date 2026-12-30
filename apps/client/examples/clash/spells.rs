//! What each spell is for. The callers read it to know who is ready, the
//! fighters to choose what to cast: a new ability is a new row here.

use drago_client::combat::spells::SpellId;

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
}

/// Where the spell is aimed, and what has to be there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum At {
    /// The point that matters: the clap, the enemy, the hurt.
    Point,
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
    pub at: At,
    /// Tiles from who casts to the point beyond which it is of no use.
    pub reach: f32,
}

const fn row(spell: SpellId, purpose: Purpose, at: At, reach: f32) -> Entry {
    Entry {
        spell,
        purpose,
        at,
        reach,
    }
}

/// Within a purpose, the first that can be cast is chosen.
pub const TABLE: &[Entry] = {
    use At::{Foes, Friend, Friends, Myself, Point};
    use Purpose as P;
    use SpellId as S;
    &[
        row(S::RunicGrip, P::Engage, Point, 6.8),
        row(S::RunicTidalPull, P::Engage, Point, 4.2),
        row(S::BattleRoar, P::Control, Myself, 3.8),
        row(S::Taunt, P::Control, Myself, 3.8),
        // The slow and heavy ones first.
        row(S::RunicSkyRain, P::Bomb, Point, 7.8),
        row(S::RunicCataclysm, P::Bomb, Point, 6.0),
        row(S::RunicDragonArrow, P::Bomb, Point, 8.5),
        row(S::RunicDance, P::Bomb, Point, 6.0),
        row(S::RunicTidalPull, P::Bomb, Point, 4.2),
        row(S::RunicWave, P::Bomb, Point, 4.5),
        row(S::RunicOverhead, P::Bomb, Point, 3.5),
        row(S::RunicFan, P::Bomb, Point, 6.0),
        row(S::RunicCircle, P::Bomb, Point, 7.0),
        row(S::RunicArrow, P::Poke, Point, 8.5),
        row(S::RunicOrb, P::Poke, Point, 8.5),
        row(S::ProtectionCircle, P::TeamDefence, Point, 5.0),
        row(S::Barrier, P::TeamDefence, Myself, 4.5),
        row(S::RunicBarrier, P::TeamDefence, Point, 5.0),
        row(S::Bulwark, P::TeamDefence, Friend, 7.0),
        row(S::Purity, P::TeamDefence, Myself, 5.5),
        row(S::DauntingAura, P::Zone, Foes, 3.5),
        row(S::HallowedGround, P::Zone, Friends, 3.5),
        row(S::Phalanx, P::Zone, Friends, 3.5),
        row(S::RunicSanctuary, P::Zone, Point, 7.0),
        row(S::StoneSkin, P::SelfDefence, Myself, 99.0),
        row(S::ShieldWall, P::SelfDefence, Myself, 99.0),
        row(S::HeavyStep, P::SelfDefence, Myself, 99.0),
        row(S::PatchUp, P::SelfDefence, Myself, 99.0),
        row(S::IceBlock, P::LastResort, Myself, 99.0),
        row(S::LifeThread, P::Heal, Myself, 6.0),
        row(S::RunicCircle, P::Heal, Point, 7.0),
        row(S::RunicCataclysm, P::Heal, Point, 6.0),
        row(S::RunicGrip, P::Heal, Point, 7.0),
        row(S::Charge, P::Mobility, Point, 9.0),
        row(S::RunicFlank, P::Mobility, Point, 6.0),
        row(S::RunicLeap, P::Mobility, Point, 6.0),
        row(S::RunicThrust, P::Mobility, Point, 4.5),
    ]
};

pub fn for_purpose(purpose: Purpose) -> impl Iterator<Item = &'static Entry> {
    TABLE.iter().filter(move |entry| entry.purpose == purpose)
}

/// The row of a spell with this purpose.
pub fn entry(spell: SpellId, purpose: Purpose) -> Option<&'static Entry> {
    for_purpose(purpose).find(|entry| entry.spell == spell)
}
