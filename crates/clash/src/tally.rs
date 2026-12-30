//! What happened: the engages and what they cost, the best fighters and who
//! won. It only reads the game.

use bevy::{platform::collections::HashSet, prelude::*};
use drago_rules::{
    battle::Team,
    combat::{
        cast::CombatEvent,
        damage::{Dead, Died, Health},
        definition::{EffectKind, School, Side, SpellDef},
        effects::Cause,
        fight::Blow,
        spells::{SpellId, StatusId},
        stats::{Sheet, defence_multiplier},
        status::Statuses,
    },
};

use crate::{Clash, army::Army, roster::ROLES};

/// After these seconds the side with more survivors wins.
pub const LIMIT: f32 = 270.0;
/// Seconds after the clap that its damage, deaths and healing belong to it.
const CLAP: f32 = 4.0;
/// Seconds after which the result of an engage is known.
pub const RESULT: f32 = 8.0;
/// Tiles around the engage where the fallen belong to it.
const AROUND: f32 = 10.0;
/// Health and seconds that make a death a "one-shot": from over this part of it,
/// within this time.
const WHOLE: f32 = 0.8;
const SUDDEN: f32 = 1.5;

/// The new defences, each with the status that who is covered carries.
pub const DEFENCES: [(SpellId, StatusId); 5] = [
    (SpellId::DauntingAura, StatusId::Cowed),
    (SpellId::HallowedGround, StatusId::Consecrated),
    (SpellId::Phalanx, StatusId::PhalanxGuard),
    (SpellId::RunicSanctuary, StatusId::Steadfast),
    (SpellId::IceBlock, StatusId::IceBound),
];

/// One cast of a new defence, and who it covered: enemies for the aura, friends
/// for the others.
pub struct Defence {
    /// Its place in [`DEFENCES`].
    pub ability: usize,
    pub side: Team,
    caster: Entity,
    pub covered: HashSet<usize>,
}

/// What the side that takes an engage lost to it, by role in the order of
/// [`Role::ALL`](crate::roster::Role::ALL).
#[derive(Clone, Copy, Default)]
pub struct Cost {
    pub caught: [u32; ROLES],
    pub deaths: [u32; ROLES],
    pub one_shots: [u32; ROLES],
    pub taken: f32,
    /// Stopped by the shields, and by defences and armor.
    pub shielded: f32,
    pub stopped: f32,
    /// Stopped by the daunting aura on who struck.
    pub cowed: f32,
    pub healed: f32,
}

impl Cost {
    pub fn add(&mut self, other: &Self) {
        for role in 0..ROLES {
            self.caught[role] += other.caught[role];
            self.deaths[role] += other.deaths[role];
            self.one_shots[role] += other.one_shots[role];
        }
        self.taken += other.taken;
        self.shielded += other.shielded;
        self.stopped += other.stopped;
        self.cowed += other.cowed;
        self.healed += other.healed;
    }
}

pub struct Engage {
    pub side: Team,
    pub squad: usize,
    pub at: Vec2,
    pub started: f32,
    /// When the clap landed and the others threw on it.
    pub landed: Option<f32>,
    /// Who went in first.
    pub inside: usize,
    /// Enemies hit while it lasted, by their place in the army.
    pub caught: HashSet<usize>,
    /// Fallen near it, Azzurri first.
    pub fallen: [u32; 2],
    pub cost: Cost,
}

impl Engage {
    pub fn new(side: Team, squad: usize, at: Vec2, started: f32, inside: usize) -> Self {
        Self {
            side,
            squad,
            at,
            started,
            landed: None,
            inside,
            caught: default(),
            fallen: [0; 2],
            cost: default(),
        }
    }

    pub fn is_settled(&self, clock: f32) -> bool {
        clock - self.started >= RESULT
    }

    /// From its start to a little after the clap.
    fn is_open(&self, clock: f32) -> bool {
        clock - self.landed.unwrap_or(self.started) <= CLAP
    }
}

#[derive(Clone, Copy, Default)]
pub struct Stat {
    pub kills: u32,
    pub deaths: u32,
    pub damage: f32,
    pub healing: f32,
    /// Damage stopped by the shields it gave.
    pub shielding: f32,
    /// Who hurt this fighter last.
    pub last: Option<usize>,
    /// Who gave it a shield last: the game does not say whose shield stops a
    /// blow, so the last one gets the credit.
    guard: Option<usize>,
    /// When it was last almost whole.
    whole_at: f32,
}

#[derive(Resource, Default)]
pub struct Tally {
    pub engages: Vec<Engage>,
    pub stats: Vec<Stat>,
    pub deaths: [u32; 2],
    /// Deaths from almost whole in a moment, by role, in engages or not.
    pub one_shots: [u32; ROLES],
    /// Every cast of the new defences.
    pub defences: Vec<Defence>,
    pub first_contact: Option<f32>,
    /// The winner, if any, and when.
    pub over: Option<(Option<Team>, f32)>,
}

type Body = (&'static Health, &'static Sheet, &'static Statuses);

/// Whether a spell shields the friends it hits, and who casts it.
fn shields(def: &SpellDef) -> (bool, bool) {
    let trail = def.trail.map_or(&[][..], |trail| trail.effects);
    let mut given = (false, false);
    for effect in def.effects().chain(trail) {
        let is_shield = match effect.kind {
            EffectKind::Apply(dose)
            | EffectKind::ApplyAfterHits { dose, .. }
            | EffectKind::ApplyOnRecast { dose, .. } => dose.shield > 0.0,
            EffectKind::ShieldPerTarget { .. } => true,
            _ => false,
        };
        let is_own = effect.on_caster || matches!(effect.kind, EffectKind::ShieldPerTarget { .. });
        if is_shield && is_own {
            given.1 = true;
        } else if is_shield && effect.side == Side::Allied {
            given.0 = true;
        }
    }
    given
}

/// Remembers who shielded whom, and gives them what the shields stop.
fn credit_shields(event: &CombatEvent, army: &Army, stats: &mut [Stat]) {
    match *event {
        CombatEvent::Absorbed { target, amount } => {
            let guard = army.index_of(target).and_then(|it| stats[it].guard);
            if let Some(guard) = guard {
                stats[guard].shielding += amount;
            }
        }
        CombatEvent::Step {
            caster,
            spell,
            rune,
            area,
            at,
            ..
        } => {
            let (friends, own) = shields(spell.runic_def(rune));
            if !friends && !own {
                return;
            }
            let Some(giver) = army.index_of(caster) else {
                return;
            };
            if own {
                stats[giver].guard = Some(giver);
            }
            if friends {
                for (it, seen) in army.living(army.minds[giver].side) {
                    // What aims at a single person has no area.
                    if area.touches(seen.at, 0.3) || at.distance(seen.at) <= 0.5 {
                        stats[it].guard = Some(giver);
                    }
                }
            }
        }
        _ => {}
    }
}

pub fn record(
    clash: Res<Clash>,
    army: Res<Army>,
    mut tally: ResMut<Tally>,
    mut blows: MessageReader<Blow>,
    mut events: MessageReader<CombatEvent>,
    mut deaths: MessageReader<Died>,
    fallen: Query<(), With<Dead>>,
    bodies: Query<Body>,
) {
    let tally = &mut *tally;
    let clock = clash.clock;
    for blow in blows.read() {
        let (Some(author), Some(target)) = (army.index_of(blow.author), army.index_of(blow.target))
        else {
            continue;
        };
        tally.stats[author].healing += blow.restored;
        if blow.side == Side::Hostile {
            tally.stats[author].damage += blow.lost;
            tally.stats[target].last = Some(author);
            tally.first_contact.get_or_insert(clock);
        }
        if blow.restored > 0.0 {
            let side = army.minds[target].side;
            let open = tally.engages.iter_mut().rev();
            if let Some(engage) = open
                .into_iter()
                .find(|engage| engage.side != side && engage.is_open(clock))
            {
                engage.cost.healed += blow.restored;
            }
        }
    }
    for event in events.read() {
        credit_shields(event, &army, &mut tally.stats);
        let (target, hit) = match *event {
            CombatEvent::Damaged {
                source,
                cause,
                school,
                target,
                amount,
            } => (target, Some((source, cause, school, amount))),
            CombatEvent::Absorbed { target, .. } => (target, None),
            CombatEvent::Released { caster, spell, .. } => {
                let ability = DEFENCES.iter().position(|(it, _)| *it == spell);
                if let (Some(ability), Some(index)) = (ability, army.index_of(caster)) {
                    // The ice covers its caster only, the others whom they reach.
                    let mut covered = HashSet::new();
                    if spell == SpellId::IceBlock {
                        covered.insert(index);
                    }
                    tally.defences.push(Defence {
                        ability,
                        side: army.minds[index].side,
                        caster,
                        covered,
                    });
                }
                continue;
            }
            // Each pulse of an area covers who stands in it.
            CombatEvent::Step {
                caster,
                spell,
                area,
                ..
            } => {
                let cast = tally.defences.iter_mut().rev().find(|defence| {
                    defence.caster == caster && DEFENCES[defence.ability].0 == spell
                });
                if let Some(defence) = cast {
                    let status = DEFENCES[defence.ability].1.def();
                    let on_enemies = spell == SpellId::DauntingAura;
                    for (it, mind) in army.minds.iter().enumerate() {
                        if (mind.side != defence.side) == on_enemies
                            && army.seen[it].is_alive
                            && area.touches(army.seen[it].at, 0.3)
                            && bodies.get(mind.entity).is_ok_and(|(.., statuses)| {
                                statuses.iter().any(|active| active.def == status)
                            })
                        {
                            defence.covered.insert(it);
                        }
                    }
                }
                continue;
            }
            _ => continue,
        };
        let Some(victim) = army.index_of(target) else {
            continue;
        };
        let side = army.minds[victim].side;
        let role = army.minds[victim].role() as usize;
        let Some(engage) = tally
            .engages
            .iter_mut()
            .rev()
            .find(|engage| engage.side != side && engage.is_open(clock))
        else {
            continue;
        };
        if let CombatEvent::Absorbed { amount, .. } = *event {
            engage.cost.shielded += amount;
            continue;
        }
        let Some((source, cause, school, amount)) = hit else {
            continue;
        };
        engage.cost.taken += amount;
        // The aura takes half from who strikes: as much as got through.
        let is_cowed = source
            .and_then(|source| bodies.get(source).ok())
            .is_some_and(|(.., statuses)| {
                statuses
                    .iter()
                    .any(|active| active.def == StatusId::Cowed.def())
            });
        if is_cowed {
            engage.cost.cowed += amount;
        }
        // What the body took away, told by what is left.
        if let Ok((_, sheet, statuses)) = bodies.get(target) {
            let armor = match school {
                School::Physical => sheet.0.physical_defence,
                School::Magic => sheet.0.magic_defence,
            };
            let part = statuses.taken_multiplier()
                * statuses.taken_from_players_multiplier()
                * defence_multiplier(armor * statuses.defence_multiplier(school));
            engage.cost.stopped += amount * (1.0 / part.max(0.05) - 1.0);
        }
        let is_of_the_engage = matches!(cause, Cause::Spell(_))
            && source
                .and_then(|source| army.index_of(source))
                .is_some_and(|source| army.minds[source].squad == engage.squad);
        if is_of_the_engage && engage.caught.insert(victim) {
            engage.cost.caught[role] += 1;
        }
    }
    for Died(entity) in deaths.read() {
        let Some(victim) = army.index_of(*entity) else {
            continue;
        };
        let side = army.minds[victim].side;
        let role = army.minds[victim].role() as usize;
        tally.deaths[side as usize] += 1;
        tally.stats[victim].deaths += 1;
        if let Some(killer) = tally.stats[victim].last {
            tally.stats[killer].kills += 1;
        }
        let is_one_shot = clock - tally.stats[victim].whole_at <= SUDDEN;
        tally.one_shots[role] += u32::from(is_one_shot);
        if let Some(engage) = tally
            .engages
            .iter_mut()
            .rev()
            .find(|engage| engage.side != side && engage.is_open(clock))
        {
            engage.cost.deaths[role] += 1;
            engage.cost.one_shots[role] += u32::from(is_one_shot);
        }
        let at = army.seen[victim].at;
        // The nearest of the engages still open.
        let nearest = tally
            .engages
            .iter_mut()
            .filter(|engage| !engage.is_settled(clock) && engage.at.distance(at) <= AROUND)
            .min_by(|a, b| a.at.distance(at).total_cmp(&b.at.distance(at)));
        if let Some(engage) = nearest {
            engage.fallen[side as usize] += 1;
        }
    }
    for (mind, stat) in army.minds.iter().zip(&mut tally.stats) {
        if bodies
            .get(mind.entity)
            .is_ok_and(|(health, ..)| health.fraction() > WHOLE)
        {
            stat.whole_at = clock;
        }
    }

    if tally.over.is_none() {
        let alive = Team::ALL.map(|side| {
            let of_side = army.minds.iter().filter(|mind| mind.side == side);
            of_side.filter(|mind| !fallen.contains(mind.entity)).count()
        });
        if alive.contains(&0) || clock >= LIMIT {
            let winner = match alive[0].cmp(&alive[1]) {
                std::cmp::Ordering::Greater => Some(Team::Blue),
                std::cmp::Ordering::Less => Some(Team::Red),
                std::cmp::Ordering::Equal => None,
            };
            tally.over = Some((winner, clock));
        }
    }
}
