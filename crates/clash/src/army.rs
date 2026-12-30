//! What the heads of the fighters know: everybody, where they are and what is
//! about to fall on the ground.

use bevy::prelude::*;
use bevy_replicon::prelude::ClientId;
use drago_rules::{
    actors::Position,
    battle::Team,
    combat::{
        cast::{ActiveSpell, Casting, step_area},
        damage::{Dead, Health},
        definition::{Shape, Side, SpellDef},
        mana::Mana,
        shapes::Area,
        spells::{SpellId, StatusId},
        status::Statuses,
    },
};

use crate::{
    caller::Squad,
    roster::{Build, Role},
};

/// One head.
#[derive(Clone, Copy)]
pub struct Mind {
    pub entity: Entity,
    pub client: ClientId,
    pub side: Team,
    pub party: u32,
    pub squad: usize,
    pub build: Build,
    /// Place in the formation: tiles behind the front and along the line.
    pub depth: f32,
    pub across: f32,
    /// Where to stand out of an area on the ground, and until when.
    pub evasion: Option<(Vec2, f32)>,
    /// Until when the party goes around the enemy, and on which end.
    pub flank: Option<(f32, f32)>,
    /// Somebody else holds the controls.
    pub is_played: bool,
    /// Claps of the enemy it was called to answer.
    pub answers: u32,
}

impl Mind {
    pub fn role(&self) -> Role {
        self.build.role
    }
}

/// A fighter as the others see it in this step.
#[derive(Clone, Copy)]
pub struct Seen {
    pub side: Team,
    pub role: Role,
    pub at: Vec2,
    pub health: f32,
    pub fraction: f32,
    pub mana: f32,
    pub is_alive: bool,
    pub is_held: bool,
    /// In a block of ice: nothing reaches it.
    pub is_frozen: bool,
    /// Carries the arcane mark, or the surge: not to give them twice.
    pub is_marked: bool,
    pub is_surging: bool,
    pub casting: Option<SpellId>,
}

/// A clap that a side is taking, and who of it was called to answer.
pub struct Clap {
    pub point: Vec2,
    pub until: f32,
    pub calls: Vec<Call>,
}

/// One who was called, and with which area: none for any defence of the team.
#[derive(Clone, Copy)]
pub struct Call {
    pub who: usize,
    pub spell: Option<SpellId>,
}

/// An area of one side that is about to hit.
#[derive(Clone, Copy)]
pub struct Danger {
    pub side: Team,
    pub area: Area,
}

#[derive(Resource, Default)]
pub struct Army {
    pub minds: Vec<Mind>,
    pub squads: Vec<Squad>,
    pub seen: Vec<Seen>,
    pub dangers: Vec<Danger>,
    /// When each side may next send a party around.
    pub flank_at: [f32; 2],
    /// The side that engages next, and when the last engage began.
    pub turn: Option<Team>,
    pub engaged_at: f32,
    /// What each side is taking now.
    pub claps: [Option<Clap>; 2],
    /// Claps each side has taken, to share the areas in turns.
    pub taken: [usize; 2],
}

impl Army {
    /// The living of a side.
    pub fn living(&self, side: Team) -> impl Iterator<Item = (usize, &Seen)> {
        self.seen
            .iter()
            .enumerate()
            .filter(move |(_, seen)| seen.side == side && seen.is_alive)
    }

    pub fn index_of(&self, entity: Entity) -> Option<usize> {
        self.minds.iter().position(|mind| mind.entity == entity)
    }
}

type Looked = (
    &'static Position,
    &'static Health,
    &'static Mana,
    &'static Statuses,
    Option<&'static Casting>,
    Has<Dead>,
);

pub fn observe(
    mut army: ResMut<Army>,
    people: Query<Looked>,
    casters: Query<(Entity, &Casting, &Position), Without<Dead>>,
    spells: Query<&ActiveSpell>,
    places: Query<&Position>,
) {
    let army = &mut *army;
    army.seen.clear();
    for mind in &army.minds {
        // Who is gone counts as fallen.
        let seen = people.get(mind.entity).map_or(
            Seen {
                side: mind.side,
                role: mind.role(),
                at: Vec2::ZERO,
                health: 0.0,
                fraction: 0.0,
                mana: 0.0,
                is_alive: false,
                is_held: false,
                is_frozen: false,
                is_marked: false,
                is_surging: false,
                casting: None,
            },
            |(position, health, mana, statuses, casting, dead)| Seen {
                side: mind.side,
                role: mind.role(),
                at: position.0,
                health: health.current,
                fraction: health.fraction(),
                mana: mana.fraction(),
                is_alive: !dead,
                is_held: statuses.is_stunned() || statuses.is_rooted() || statuses.is_silenced(),
                is_frozen: statuses.is_untouchable(),
                is_marked: statuses.level_of(StatusId::ArcaneMark.def()) > 0,
                is_surging: statuses.level_of(StatusId::ArcaneSurge.def()) > 0,
                casting: casting.map(|casting| casting.spell),
            },
        );
        army.seen.push(seen);
    }

    army.dangers.clear();
    let side_of = |minds: &[Mind], entity: Entity| {
        let mind = minds.iter().find(|mind| mind.entity == entity);
        mind.map(|mind| mind.side)
    };
    for (entity, casting, position) in &casters {
        let def = casting.spell.runic_def(casting.rune);
        let Some(side) =
            side_of(&army.minds, entity).filter(|_| is_worth_fleeing(casting.spell, def))
        else {
            continue;
        };
        let aim = &casting.aim;
        let area = if casting.spell == SpellId::RunicDragonArrow {
            Some(Area {
                shape: Shape::Line {
                    length: def.range,
                    width: 2.5,
                },
                origin: position.0,
                direction: aim.direction,
            })
        } else {
            def.steps.first().map(|step| {
                let unit = aim.unit.and_then(|unit| places.get(unit).ok());
                let unit = unit.map_or(aim.point, |at| at.0);
                step_area(def, step, aim, position.0, unit)
            })
        };
        if let Some(area) = area {
            army.dangers.push(Danger { side, area });
        }
    }
    for active in &spells {
        let def = active.spell.runic_def(active.rune);
        let (Some(side), Some(step)) = (
            side_of(&army.minds, active.caster).filter(|_| is_worth_fleeing(active.spell, def)),
            def.steps.get(active.next_step),
        ) else {
            continue;
        };
        let Ok(caster) = places.get(active.caster) else {
            continue;
        };
        let unit = active.aim.unit.and_then(|unit| places.get(unit).ok());
        let unit = unit.map_or(active.aim.point, |at| at.0);
        let area = step_area(def, step, &active.aim, caster.0, unit);
        army.dangers.push(Danger { side, area });
    }
}

/// The big areas that leave the time to step out of them, unless their rune only
/// helps who cast them.
fn is_worth_fleeing(spell: SpellId, def: &SpellDef) -> bool {
    def.affects(Side::Hostile)
        && matches!(
            spell,
            SpellId::RunicCataclysm
                | SpellId::RunicSkyRain
                | SpellId::RunicGrip
                | SpellId::RunicTidalPull
                | SpellId::RunicCircle
                | SpellId::RunicOverhead
                | SpellId::RunicWave
                | SpellId::RunicDragonArrow
        )
}
