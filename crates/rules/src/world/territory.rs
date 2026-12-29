//! The one territory that two guilds fight for: its marked plot, what stands on
//! it, who owns it and how far the siege has got.
//!
//! Everything here is plain data with explicit transitions. Who may do what is
//! asked here too, so that a client can know in advance what the host will
//! answer; where characters stand and what they carry is up to [`crate::siege`].

use bevy::prelude::*;
use serde::{Deserialize, Serialize};

use super::{
    grid::{Map, tile_of},
    heights::square,
};
use crate::{
    config::REACH,
    items::catalog::ItemId,
    siege::{Guild, GuildId, GuildRank},
};

/// Slots of the perimeter: ten walls and two gates.
pub const SLOTS: usize = 12;
/// Tiles from the core to the perimeter.
pub const PERIMETER: i32 = 7;
/// Tiles from the core to the border of the clearing.
pub const CLEARING: i32 = 12;

pub const WALL_HEALTH: f32 = 300.0;
pub const GATE_HEALTH: f32 = 200.0;
pub const CORE_HEALTH: f32 = 400.0;
/// Health that one blow of a mallet or of a pickaxe takes away.
pub const BLOW: f32 = 10.0;
/// Seconds between two blows with a normal attack speed.
pub const BLOW_EVERY: f32 = 1.2;
/// Pieces of material for a wall or a gate.
pub const COST: u32 = 5;

/// Seconds of each part of a siege.
pub const PREPARATION: f32 = 60.0;
pub const BREACH: f32 = 300.0;
pub const INTERVAL: f32 = 60.0;
pub const DECISIVE: f32 = 300.0;
/// Seconds to claim the broken core.
pub const CLAIM_TIME: f32 = 20.0;
/// An attacker this close to the core has breached the base.
pub const BREACH_REACH: f32 = 2.5;

/// Clocks this close to zero have run out.
const ALMOST: f32 = 0.0001;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SlotKind {
    Wall,
    Gate,
}

impl SlotKind {
    pub const fn health(self) -> f32 {
        match self {
            Self::Wall => WALL_HEALTH,
            Self::Gate => GATE_HEALTH,
        }
    }

    /// What it takes from the bag of who builds it.
    pub const fn cost(self) -> (ItemId, u32) {
        match self {
            Self::Wall => (ItemId::Limestone, COST),
            Self::Gate => (ItemId::LightWood, COST),
        }
    }
}

/// A straight run of tiles of the perimeter, counted from the core.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Slot {
    pub kind: SlotKind,
    from: IVec2,
    step: IVec2,
    length: i32,
}

impl Slot {
    const fn row(kind: SlotKind, x: i32, y: i32, length: i32) -> Self {
        Self {
            kind,
            from: IVec2::new(x, y),
            step: IVec2::X,
            length,
        }
    }

    const fn column(kind: SlotKind, x: i32, y: i32, length: i32) -> Self {
        Self {
            kind,
            from: IVec2::new(x, y),
            step: IVec2::Y,
            length,
        }
    }

    /// Its tiles, from the core.
    pub fn offsets(self) -> impl Iterator<Item = IVec2> {
        (0..self.length).map(move |index| self.from + self.step * index)
    }
}

/// North (towards smaller `y`), south, then west and east with their gate.
const LAYOUT: [Slot; SLOTS] = {
    use SlotKind::{Gate, Wall};
    [
        Slot::row(Wall, -7, -7, 5),
        Slot::row(Wall, -2, -7, 5),
        Slot::row(Wall, 3, -7, 5),
        Slot::row(Wall, -7, 7, 5),
        Slot::row(Wall, -2, 7, 5),
        Slot::row(Wall, 3, 7, 5),
        Slot::column(Wall, -7, -6, 5),
        Slot::column(Gate, -7, -1, 3),
        Slot::column(Wall, -7, 2, 5),
        Slot::column(Wall, 7, -6, 5),
        Slot::column(Gate, 7, -1, 3),
        Slot::column(Wall, 7, 2, 5),
    ]
};

/// Something of the plot that can be struck.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum StructureRef {
    Piece(u8),
    Core,
}

/// The marked ground of the territory.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Plot {
    /// Middle of the tile of the core.
    pub center: Vec2,
}

impl Plot {
    pub fn slots() -> &'static [Slot] {
        &LAYOUT
    }

    pub fn core_tile(&self) -> IVec2 {
        tile_of(self.center)
    }

    /// Tiles of the map under a slot. None for a number that is not one.
    pub fn tiles(&self, slot: usize) -> impl Iterator<Item = IVec2> {
        let core = self.core_tile();
        let offsets = LAYOUT.get(slot).into_iter().flat_map(|slot| slot.offsets());
        offsets.map(move |offset| core + offset)
    }

    pub fn slot_at(&self, at: IVec2) -> Option<usize> {
        (0..SLOTS).find(|slot| self.tiles(*slot).any(|tile| tile == at))
    }

    /// Whether a position is on the clearing, walls included.
    pub fn contains(&self, position: Vec2) -> bool {
        let offset = (position - self.center).abs();
        offset.max_element() <= CLEARING as f32 + 0.5
    }

    fn tiles_of(&self, target: StructureRef) -> impl Iterator<Item = IVec2> {
        let (slot, core) = match target {
            StructureRef::Piece(slot) => (usize::from(slot), None),
            StructureRef::Core => (SLOTS, Some(self.core_tile())),
        };
        self.tiles(slot).chain(core)
    }

    /// Point of a structure closest to a position. `None` for a slot that does
    /// not exist.
    pub fn nearest_point(&self, target: StructureRef, from: Vec2) -> Option<Vec2> {
        // Just inside the tile, or the point would belong to the one next to it.
        const INSIDE: f32 = 0.001;
        self.tiles_of(target)
            .map(|at| {
                let low = at.as_vec2() + INSIDE;
                from.clamp(low, at.as_vec2() + 1.0 - INSIDE)
            })
            .min_by(|a, b| {
                from.distance_squared(*a)
                    .total_cmp(&from.distance_squared(*b))
            })
    }

    /// Whether hands arrive from a position to a structure: its nearest point is
    /// within reach, and no other wall or cliff stands before it.
    pub fn reaches(&self, map: &Map, from: Vec2, target: StructureRef) -> bool {
        let Some(point) = self.nearest_point(target, from) else {
            return false;
        };
        if from.distance(point) > REACH {
            return false;
        }
        // Not `has_barrier` up to the point: the wall that is struck is one.
        let steps = (from.distance(point) / 0.1).ceil().max(1.0) as i32;
        let mut last = from;
        for step in 1..=steps {
            let at = from.lerp(point, step as f32 / steps as f32);
            if self.tiles_of(target).any(|own| own == tile_of(at)) {
                return true;
            }
            if map.has_barrier(last, at) {
                return false;
            }
            last = at;
        }
        true
    }
}

/// The parts of a siege, with the seconds left.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub enum Phase {
    #[default]
    Peace,
    Preparation {
        attacker: GuildId,
        left: f32,
    },
    Breach {
        attacker: GuildId,
        left: f32,
    },
    Interval {
        attacker: GuildId,
        left: f32,
    },
    Decisive {
        attacker: GuildId,
        left: f32,
    },
}

impl Phase {
    pub fn attacker(self) -> Option<GuildId> {
        match self {
            Self::Peace => None,
            Self::Preparation { attacker, .. }
            | Self::Breach { attacker, .. }
            | Self::Interval { attacker, .. }
            | Self::Decisive { attacker, .. } => Some(attacker),
        }
    }

    /// Seconds before this part ends. Zero in peace.
    pub fn left(self) -> f32 {
        match self {
            Self::Peace => 0.0,
            Self::Preparation { left, .. }
            | Self::Breach { left, .. }
            | Self::Interval { left, .. }
            | Self::Decisive { left, .. } => left,
        }
    }

    fn left_mut(&mut self) -> Option<&mut f32> {
        match self {
            Self::Peace => None,
            Self::Preparation { left, .. }
            | Self::Breach { left, .. }
            | Self::Interval { left, .. }
            | Self::Decisive { left, .. } => Some(left),
        }
    }
}

/// Why something of the siege cannot be done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Refusal {
    NoGuild,
    NotLeader,
    NotOwner,
    IsOwner,
    NotAttacker,
    WrongPhase,
    NoSlot,
    SlotTaken,
    Occupied,
    NotOnPlot,
    NoMaterials,
    NoBanner,
    NothingThere,
    NoMallet,
    NoPickaxe,
    Protected,
}

impl Refusal {
    pub const fn message(self) -> &'static str {
        match self {
            Self::NoGuild => "Non fai parte di una gilda",
            Self::NotLeader => "Solo un capo della gilda può farlo",
            Self::NotOwner => "Il territorio non è della tua gilda",
            Self::IsOwner => "Il territorio è già della tua gilda",
            Self::NotAttacker => "Solo gli assedianti possono farlo",
            Self::WrongPhase => "Non in questa fase",
            Self::NoSlot => "Qui non si può costruire",
            Self::SlotTaken => "Qui c'è già una struttura",
            Self::Occupied => "C'è qualcuno dove andrebbe la struttura",
            Self::NotOnPlot => "Sei troppo lontano dal territorio",
            Self::NoMaterials => "Ti mancano i materiali",
            Self::NoBanner => "Serve uno stendardo da campo nello zaino",
            Self::NothingThere => "Non c'è più niente da colpire",
            Self::NoMallet => "Serve un mazzuolo come attrezzo",
            Self::NoPickaxe => "Serve un piccone come attrezzo",
            Self::Protected => "Il Nucleo è ancora intatto",
        }
    }
}

/// What gets saved: a restart always begins in peace with a whole core.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct SavedTerritory {
    pub owner: GuildId,
    pub pieces: [Option<f32>; SLOTS],
}

/// State of the territory, the same on the host and on every client.
#[derive(Resource, Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Territory {
    pub owner: GuildId,
    /// Health of what stands on each slot. None = empty.
    pub pieces: [Option<f32>; SLOTS],
    pub core: f32,
    pub phase: Phase,
}

impl Default for Territory {
    fn default() -> Self {
        Self {
            owner: GuildId::Wolves,
            pieces: [None; SLOTS],
            core: CORE_HEALTH,
            phase: Phase::Peace,
        }
    }
}

impl Territory {
    pub fn saved(&self) -> SavedTerritory {
        SavedTerritory {
            owner: self.owner,
            pieces: self.pieces,
        }
    }

    /// The territory as it was saved. Health out of range is brought back.
    pub fn restored(saved: SavedTerritory) -> Self {
        let mut pieces = saved.pieces;
        for (piece, slot) in pieces.iter_mut().zip(&LAYOUT) {
            *piece = piece
                .filter(|health| *health > 0.0)
                .map(|health| health.min(slot.kind.health()));
        }
        Self {
            owner: saved.owner,
            pieces,
            ..default()
        }
    }

    /// Whether clients must be told: everything but the seconds that pass.
    pub fn is_news_after(&self, told: &Self) -> bool {
        let mut now = self.clone();
        if now.phase.attacker() == told.phase.attacker()
            && std::mem::discriminant(&now.phase) == std::mem::discriminant(&told.phase)
            && let Some(left) = now.phase.left_mut()
        {
            *left = told.phase.left();
        }
        now != *told
    }

    pub fn may_build(&self, guild: Option<Guild>, slot: u8) -> Result<SlotKind, Refusal> {
        let guild = guild.ok_or(Refusal::NoGuild)?;
        if guild.id != self.owner {
            return Err(Refusal::NotOwner);
        }
        if guild.rank != GuildRank::Leader {
            return Err(Refusal::NotLeader);
        }
        if !matches!(self.phase, Phase::Peace | Phase::Preparation { .. }) {
            return Err(Refusal::WrongPhase);
        }
        let index = usize::from(slot);
        let kind = LAYOUT.get(index).ok_or(Refusal::NoSlot)?.kind;
        if self.pieces[index].is_some() {
            return Err(Refusal::SlotTaken);
        }
        Ok(kind)
    }

    /// Returns the guild that would attack.
    pub fn may_declare(&self, guild: Option<Guild>) -> Result<GuildId, Refusal> {
        let guild = guild.ok_or(Refusal::NoGuild)?;
        if guild.id == self.owner {
            return Err(Refusal::IsOwner);
        }
        if guild.rank != GuildRank::Leader {
            return Err(Refusal::NotLeader);
        }
        if self.phase != Phase::Peace {
            return Err(Refusal::WrongPhase);
        }
        Ok(guild.id)
    }

    fn attacking(&self, guild: Option<Guild>) -> Result<Guild, Refusal> {
        let guild = guild.ok_or(Refusal::NoGuild)?;
        match self.phase.attacker() {
            None => Err(Refusal::WrongPhase),
            Some(attacker) if attacker != guild.id => Err(Refusal::NotAttacker),
            Some(_) => Ok(guild),
        }
    }

    /// Whether the phase and the guild allow a blow. The tool is checked apart:
    /// see [`crate::siege::has_tool`].
    pub fn may_strike(&self, guild: Option<Guild>, target: StructureRef) -> Result<(), Refusal> {
        self.attacking(guild)?;
        match target {
            StructureRef::Piece(slot) => {
                let piece = self.pieces.get(usize::from(slot));
                if piece.ok_or(Refusal::NoSlot)?.is_none() {
                    return Err(Refusal::NothingThere);
                }
                if !matches!(self.phase, Phase::Breach { .. } | Phase::Decisive { .. }) {
                    return Err(Refusal::WrongPhase);
                }
            }
            StructureRef::Core => {
                if !matches!(self.phase, Phase::Decisive { .. }) {
                    return Err(Refusal::WrongPhase);
                }
                if self.core <= 0.0 {
                    return Err(Refusal::NothingThere);
                }
            }
        }
        Ok(())
    }

    /// Gates open only for the guild that owns the territory.
    pub fn may_pass(&self, guild: Option<Guild>, slot: u8) -> Result<(), Refusal> {
        let index = usize::from(slot);
        let is_gate = LAYOUT
            .get(index)
            .is_some_and(|slot| slot.kind == SlotKind::Gate);
        if !is_gate {
            return Err(Refusal::NoSlot);
        }
        if self.pieces[index].is_none() {
            return Err(Refusal::NothingThere);
        }
        if guild.ok_or(Refusal::NoGuild)?.id != self.owner {
            return Err(Refusal::NotOwner);
        }
        Ok(())
    }

    /// Whether the phase, the core and the guild allow a claim. The banner is
    /// checked apart.
    pub fn may_claim(&self, guild: Option<Guild>) -> Result<(), Refusal> {
        let guild = self.attacking(guild)?;
        if !matches!(self.phase, Phase::Decisive { .. }) {
            return Err(Refusal::WrongPhase);
        }
        if self.core > 0.0 {
            return Err(Refusal::Protected);
        }
        if guild.rank != GuildRank::Leader {
            return Err(Refusal::NotLeader);
        }
        Ok(())
    }

    /// Raises a whole piece on an empty slot.
    pub fn build(&mut self, slot: u8) -> bool {
        let index = usize::from(slot);
        let is_open = matches!(self.phase, Phase::Peace | Phase::Preparation { .. });
        let Some(layout) = LAYOUT.get(index).filter(|_| is_open) else {
            return false;
        };
        if self.pieces[index].is_some() {
            return false;
        }
        self.pieces[index] = Some(layout.kind.health());
        true
    }

    /// One blow. Returns whether the structure fell with it.
    pub fn damage(&mut self, target: StructureRef) -> bool {
        match target {
            StructureRef::Piece(slot) => {
                let Some(piece) = self.pieces.get_mut(usize::from(slot)) else {
                    return false;
                };
                let Some(health) = *piece else {
                    return false;
                };
                *piece = Some(health - BLOW).filter(|left| *left > 0.0);
                piece.is_none()
            }
            StructureRef::Core => {
                let was_whole = self.core > 0.0;
                self.core = (self.core - BLOW).max(0.0);
                was_whole && self.core <= 0.0
            }
        }
    }

    /// Peace -> preparation.
    pub fn declare(&mut self, attacker: GuildId) -> bool {
        let is_allowed = self.phase == Phase::Peace && attacker != self.owner;
        if is_allowed {
            self.phase = Phase::Preparation {
                attacker,
                left: PREPARATION,
            };
        }
        is_allowed
    }

    /// Breach -> interval: an attacker reached the core.
    pub fn breach(&mut self) -> bool {
        let Phase::Breach { attacker, .. } = self.phase else {
            return false;
        };
        self.phase = Phase::Interval {
            attacker,
            left: INTERVAL,
        };
        true
    }

    /// The claim of the broken core: the attackers own the territory, and what
    /// stands stays as it is.
    pub fn conquer(&mut self) -> bool {
        let Phase::Decisive { attacker, .. } = self.phase else {
            return false;
        };
        if self.core > 0.0 {
            return false;
        }
        self.owner = attacker;
        self.end();
        true
    }

    /// Back to peace with a whole core. Pieces never heal nor come back.
    pub fn end(&mut self) {
        self.phase = Phase::Peace;
        self.core = CORE_HEALTH;
    }

    /// Time passes. Preparation and interval lead to the next round; a round
    /// that runs out ends the siege, and then it returns true.
    pub fn pass(&mut self, seconds: f32) -> bool {
        let Some(left) = self.phase.left_mut() else {
            return false;
        };
        *left -= seconds;
        if *left > ALMOST {
            return false;
        }
        match self.phase {
            Phase::Preparation { attacker, .. } => {
                self.phase = Phase::Breach {
                    attacker,
                    left: BREACH,
                };
                false
            }
            Phase::Interval { attacker, .. } => {
                self.phase = Phase::Decisive {
                    attacker,
                    left: DECISIVE,
                };
                false
            }
            Phase::Peace | Phase::Breach { .. } | Phase::Decisive { .. } => {
                self.end();
                true
            }
        }
    }

    /// On a client only the clock runs: the server says when a part ends.
    pub(crate) fn run_clock(&mut self, seconds: f32) {
        if let Some(left) = self.phase.left_mut() {
            *left = (*left - seconds).max(0.0);
        }
    }

    /// Whether the walls of the map are those of the pieces that stand.
    pub fn is_raised(&self, plot: Plot, map: &Map) -> bool {
        (0..SLOTS).all(|slot| {
            let stands = self.pieces[slot].is_some();
            plot.tiles(slot)
                .all(|at| map.tile(at).is_some_and(|tile| tile.is_wall() == stands))
        })
    }

    /// Writes the pieces in the map, where movement, paths, reach and drawing
    /// read them. Returns the tiles that became walls.
    pub fn raise(&self, plot: Plot, map: &mut Map) -> Vec<IVec2> {
        let mut built = Vec::new();
        for slot in 0..SLOTS {
            let stands = self.pieces[slot].is_some();
            for at in plot.tiles(slot) {
                let Some(tile) = map.tile_mut(at) else {
                    continue;
                };
                if stands && !tile.is_wall() {
                    tile.build_wall();
                    built.push(at);
                } else if !stands && tile.is_wall() {
                    tile.set_height(tile.height());
                }
            }
        }
        built
    }
}

/// Flat empty ground with the blocked tile of the core in the middle.
pub(super) fn clear(map: &mut Map, plot: Plot) {
    for offset in square(CLEARING + 1) {
        if let Some(tile) = map.tile_mut(plot.core_tile() + offset) {
            tile.set_height(0);
            tile.set_prop(None);
        }
    }
    if let Some(tile) = map.tile_mut(plot.core_tile()) {
        tile.block();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LEADER: Guild = Guild {
        id: GuildId::Ravens,
        rank: GuildRank::Leader,
    };

    fn run(territory: &mut Territory, seconds: f32) -> bool {
        territory.pass(seconds)
    }

    #[test]
    fn the_perimeter_is_closed_and_has_no_tile_twice() {
        let plot = Plot {
            center: Vec2::splat(100.5),
        };
        let mut tiles: Vec<IVec2> = (0..SLOTS).flat_map(|slot| plot.tiles(slot)).collect();
        assert!(
            tiles
                .iter()
                .all(|at| { (*at - plot.core_tile()).abs().max_element() == PERIMETER })
        );
        tiles.sort_by_key(|at| (at.x, at.y));
        tiles.dedup();
        // The whole border of a square of fifteen tiles.
        assert_eq!(tiles.len(), 56);
        let gates = Plot::slots().iter().filter(|s| s.kind == SlotKind::Gate);
        assert_eq!(gates.count(), 2);
    }

    #[test]
    fn a_siege_goes_through_its_parts() {
        let mut territory = Territory::default();
        assert!(!territory.declare(GuildId::Wolves));
        assert!(territory.declare(GuildId::Ravens));
        assert!(!territory.breach() && !territory.conquer());
        assert!(!run(&mut territory, PREPARATION));
        assert!(matches!(territory.phase, Phase::Breach { .. }));
        assert!(territory.breach());
        assert!(!run(&mut territory, INTERVAL));
        assert!(matches!(territory.phase, Phase::Decisive { .. }));
        assert_eq!(territory.may_claim(Some(LEADER)), Err(Refusal::Protected));
        assert!(!territory.conquer());
        for _ in 0..40 {
            territory.damage(StructureRef::Core);
        }
        assert_eq!(territory.may_claim(Some(LEADER)), Ok(()));
        assert!(territory.conquer());
        assert_eq!(territory.owner, GuildId::Ravens);
        assert_eq!(
            (territory.phase, territory.core),
            (Phase::Peace, CORE_HEALTH)
        );
    }

    #[test]
    fn a_round_that_runs_out_leaves_the_owner() {
        for breached in [false, true] {
            let mut territory = Territory::default();
            territory.declare(GuildId::Ravens);
            run(&mut territory, PREPARATION);
            if breached {
                territory.breach();
                run(&mut territory, INTERVAL);
                territory.damage(StructureRef::Core);
                assert!(run(&mut territory, DECISIVE));
            } else {
                assert!(run(&mut territory, BREACH));
            }
            assert_eq!(territory, Territory::default());
        }
    }

    #[test]
    fn only_the_clock_is_not_news() {
        let mut territory = Territory::default();
        territory.declare(GuildId::Ravens);
        let told = territory.clone();
        run(&mut territory, 1.0);
        assert!(!territory.is_news_after(&told));
        run(&mut territory, PREPARATION);
        assert!(territory.is_news_after(&told));
    }
}
