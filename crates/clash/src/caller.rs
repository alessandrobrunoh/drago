//! The shot-callers. Each army is split in squads that hold a stretch of the
//! line: they stay out of reach, look for a clump of enemies, go in together and
//! come back. The two sides engage in turns, when their great spells are ready
//! again, and who is being clapped shares out its defences. Of the supports,
//! one is told to lay the corridor and one to throw the orb, so that two of them
//! never spend the same spell on the same moment.

use std::f32::consts::TAU;

use bevy::prelude::*;
use drago_rules::{
    battle::Team,
    combat::{
        cast::{Cooldowns, check},
        mana::Mana,
        spells::SpellId,
        status::Statuses,
    },
    items::inventory::Inventory,
    world::random::Rng,
};

use crate::{
    Clash,
    army::{Army, Call, Clap},
    field::Field,
    roster::Role,
    spells::{self, Purpose},
    tally::{Engage, Tally},
};

/// Seconds between two decisions of a caller.
const BEAT: u64 = 6;
/// Tiles kept between the two fronts while nobody goes in.
const GAP: f32 = 9.0;
/// How far a front moves in a second.
const PACE: f32 = 2.8;
/// Seconds of the parts of an engage.
const DIVE_AT_MOST: f32 = 3.2;
const BOMB: f32 = 1.4;
const COLLAPSE: f32 = 4.5;
const RETREAT: f32 = 3.5;
/// Seconds of a flank.
pub const FLANK: f32 = 14.0;
/// Seconds between an engage and the next one: about the wait of the great
/// spells.
const RHYTHM: f32 = 27.0;
/// Seconds after which a side goes in even with some spells still waiting.
const LATE: f32 = 8.0;
/// Seconds that who is called keeps answering a clap.
const ANSWER: f32 = 4.0;
/// Tiles behind the first enemy that a clap reaches with ease, and those past
/// which it does not reach at all. In between, every tile makes it less worth
/// it: the back line is caught only by a good engage on a clump.
const FRONT_LINE: f32 = 3.0;
const DEEPEST: f32 = 7.0;
/// Seconds of the battle after which the first engage is for whoever takes it.
const FIRST_AT_MOST: f32 = 22.0;
/// Tiles from who throws the orb to its clump, a few steps included.
const HEX: f32 = 11.0;
/// Tiles around an engage where those who cast and heal are worth the orb.
const BEHIND: f32 = 9.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stage {
    Formation,
    Study,
    Dive,
    Bomb,
    Collapse,
    Retreat,
}

impl Stage {
    pub fn is_engaged(self) -> bool {
        matches!(self, Self::Dive | Self::Bomb | Self::Collapse)
    }
}

pub struct Squad {
    pub side: Team,
    pub members: Vec<usize>,
    /// Where it belongs along the line, and where it is now.
    home: f32,
    pub lane: f32,
    /// Tiles of its front towards the enemy, from the middle of the field.
    pub front: f32,
    pub stage: Stage,
    since: f32,
    ready_at: f32,
    /// Where the engage goes.
    pub point: Vec2,
    pub focus: Option<usize>,
    pub initiators: Vec<usize>,
    /// Who lays the corridor for this engage, or to get away from it.
    pub guide: Option<usize>,
    /// Who throws the orb now, and on which clump.
    pub hex: Option<(usize, Vec2)>,
    /// Which engage of the tally it is in.
    engage: usize,
    /// So that the squads do not step forward all together.
    dance: f32,
}

impl Squad {
    pub fn new(side: Team, home: f32, front: f32, dance: f32) -> Self {
        Self {
            side,
            members: Vec::new(),
            home,
            lane: home,
            front,
            stage: Stage::Formation,
            since: 0.0,
            ready_at: 0.0,
            point: Vec2::ZERO,
            focus: None,
            initiators: Vec::new(),
            guide: None,
            hex: None,
            engage: 0,
            dance: dance * TAU,
        }
    }

    fn enter(&mut self, stage: Stage, clock: f32) {
        self.stage = stage;
        self.since = clock;
    }

    /// The part of the line it is on, as written on the screen.
    pub fn place(&self) -> &'static str {
        if self.lane < -6.0 {
            "in alto"
        } else if self.lane > 6.0 {
            "in basso"
        } else {
            "al centro"
        }
    }
}

/// Whether a fighter can start a chain right now: the pull or the grip is ready.
type Ready<'w, 's> = Query<
    'w,
    's,
    (
        &'static Cooldowns,
        &'static Mana,
        &'static Statuses,
        &'static Inventory,
    ),
>;

/// Whether a fighter has a spell of this purpose ready right now.
fn has(ready: &Ready, entity: Entity, purpose: Purpose) -> bool {
    let Ok((cooldowns, mana, statuses, inventory)) = ready.get(entity) else {
        return false;
    };
    let rune = inventory.weapon_rune(false);
    spells::for_purpose(purpose, rune).any(|entry| {
        inventory.knows(entry.spell, false)
            // Casting a toggle that is on would switch it off.
            && !cooldowns.is_on(entry.spell)
            && check(entry.spell, rune, cooldowns, Some(mana), statuses, None).is_ok()
    })
}

/// Whether a fighter has this very spell ready.
fn has_spell(ready: &Ready, entity: Entity, spell: SpellId) -> bool {
    let Ok((cooldowns, mana, statuses, inventory)) = ready.get(entity) else {
        return false;
    };
    let rune = inventory.weapon_rune(false);
    inventory.knows(spell, false)
        && !cooldowns.is_on(spell)
        && check(spell, rune, cooldowns, Some(mana), statuses, None).is_ok()
}

/// The areas that the tanks who hold lay on one clap: the phalanx counts up to
/// three times.
const AREAS: [SpellId; 4] = [
    SpellId::DauntingAura,
    SpellId::HallowedGround,
    SpellId::Phalanx,
    SpellId::Phalanx,
];

/// The part of those who do damage that have their area spell ready.
fn loaded(army: &Army, squad: &Squad, ready: &Ready) -> f32 {
    let dealers = squad
        .members
        .iter()
        .filter(|&&it| army.seen[it].is_alive && army.seen[it].role.deals_damage());
    let total = dealers.clone().count();
    let loaded = dealers
        .filter(|&&it| has(ready, army.minds[it].entity, Purpose::Bomb))
        .count();
    loaded as f32 / total.max(1) as f32
}

/// Whether this side may start an engage now.
fn is_its_turn(army: &Army, squads: &[Squad], side: Team, clock: f32) -> bool {
    if squads.iter().any(|squad| squad.stage.is_engaged()) {
        return false;
    }
    let waited = clock - army.engaged_at;
    // The first engage is for the side the seed gave it to, unless it dawdles.
    if army.engaged_at == 0.0 {
        return army.turn == Some(side) || clock >= FIRST_AT_MOST;
    }
    let count = |side| army.living(side).count();
    let (own, theirs) = (count(side), count(side.other()));
    // Who is clearly winning presses on.
    if own >= theirs * 3 / 2 && own >= theirs + 4 {
        return waited >= RHYTHM * 0.6;
    }
    // Who does not take its turn loses it.
    (army.turn == Some(side) && waited >= RHYTHM) || waited >= RHYTHM * 1.8
}

/// The clap lands: a few of those who take it are called to protect the rest,
/// and the others keep their spells. The areas of the tanks and the sanctuary
/// are shared out one by one; of the other defences, those who gave them less
/// often go first.
fn answer(army: &mut Army, side: Team, point: Vec2, clock: f32, ready: &Ready) {
    let turn = army.taken[side as usize];
    army.taken[side as usize] += 1;
    let each = if army.minds.len() > 40 { 3 } else { 2 };
    // Who holds and heals, near enough to matter.
    let near = |army: &Army, role: Role| -> Vec<usize> {
        army.living(side)
            .filter(|(it, seen)| {
                let mind = &army.minds[*it];
                seen.role == role
                    && !mind.is_played
                    && !mind.build.is_engager
                    && seen.at.distance(point) < 11.0
            })
            .map(|(it, _)| it)
            .collect()
    };
    let mut calls = Vec::new();

    let tanks = near(army, Role::Tank);
    for (number, spell) in AREAS.into_iter().enumerate() {
        // The next in line that has it ready.
        let who = (0..tanks.len())
            .map(|step| tanks[(number + turn + step) % tanks.len()])
            .find(|&who| {
                !calls
                    .iter()
                    .any(|call: &Call| call.who == who && call.spell == Some(spell))
                    && has_spell(ready, army.minds[who].entity, spell)
            });
        if let Some(who) = who {
            calls.push(Call {
                who,
                spell: Some(spell),
            });
        }
    }

    let least = |army: &Army, found: &mut Vec<usize>| {
        found.sort_by(|&a, &b| {
            let rank = |it: usize| (army.minds[it].answers, army.seen[it].at.distance(point));
            let (a, b) = (rank(a), rank(b));
            a.0.cmp(&b.0).then(a.1.total_cmp(&b.1))
        });
    };
    let mut healers = near(army, Role::Healer);
    least(army, &mut healers);
    let sanctuary = SpellId::RunicSanctuary;
    let keeper = healers
        .iter()
        .copied()
        .find(|&it| has_spell(ready, army.minds[it].entity, sanctuary));
    if let Some(who) = keeper {
        calls.push(Call {
            who,
            spell: Some(sanctuary),
        });
        healers.retain(|&it| it != who);
    }
    // Without the areas, tanks answer as the healers do.
    let mut holding: Vec<usize> = tanks
        .iter()
        .copied()
        .filter(|&it| !calls.iter().any(|call| call.who == it))
        .collect();
    least(army, &mut holding);
    let mut supports = near(army, Role::Support);
    least(army, &mut supports);
    for mut found in [holding, healers, supports] {
        found.retain(|&it| has(ready, army.minds[it].entity, Purpose::TeamDefence));
        calls.extend(
            found
                .into_iter()
                .take(each)
                .map(|who| Call { who, spell: None }),
        );
    }

    for call in &calls {
        army.minds[call.who].answers += 1;
    }
    army.claps[side as usize] = Some(Clap {
        point,
        until: clock + ANSWER,
        calls,
    });
}

pub fn command(
    clash: Res<Clash>,
    field: Res<Field>,
    mut army: ResMut<Army>,
    mut tally: ResMut<Tally>,
    mut rng: ResMut<Rng>,
    ready: Ready,
) {
    if !clash.step.is_multiple_of(BEAT) || tally.over.is_some() {
        return;
    }
    let army = &mut *army;
    let clock = clash.clock;
    for clap in &mut army.claps {
        if clap.as_ref().is_some_and(|clap| clock >= clap.until) {
            *clap = None;
        }
    }
    let seconds = BEAT as f32 / 60.0;
    let mut squads = std::mem::take(&mut army.squads);
    join_the_few(army, &mut squads);
    // Nobody decides first every time.
    let mut order: Vec<usize> = (0..squads.len()).collect();
    if (clash.step / BEAT) % 2 == 1 {
        order.reverse();
    }
    let mut landed = Vec::new();
    // Who was going in as this decision began, the same for both sides.
    let engaging: Vec<Team> = squads
        .iter()
        .filter(|squad| squad.stage.is_engaged())
        .map(|squad| squad.side)
        .collect();
    // Where those who open for each side are running in now.
    let dives: Vec<(Team, Vec2)> = squads
        .iter()
        .filter(|squad| squad.stage == Stage::Dive)
        .filter_map(|squad| {
            let inside: Vec<Vec2> = squad
                .initiators
                .iter()
                .filter(|&&it| army.seen[it].is_alive)
                .map(|&it| army.seen[it].at)
                .collect();
            (!inside.is_empty()).then(|| {
                (
                    squad.side,
                    inside.iter().sum::<Vec2>() / inside.len() as f32,
                )
            })
        })
        .collect();
    for index in order {
        let side = squads[index].side;
        if !squads[index]
            .members
            .iter()
            .any(|&it| army.seen[it].is_alive)
        {
            continue;
        }
        let may_engage = is_its_turn(army, &squads, side, clock);
        let squad = &mut squads[index];
        let foes: Vec<(usize, f32, f32)> = army
            .living(side.other())
            .map(|(it, seen)| {
                let (forward, across) = field.read(side, seen.at);
                (it, forward, across)
            })
            .collect();
        if foes.is_empty() {
            continue;
        }
        let is_taking = engaging.contains(&side.other());
        march(squad, army, &field, &foes, clock, seconds, is_taking);
        let waited = clock - squad.since;
        match squad.stage {
            Stage::Formation => {
                if clock >= clash.lineup {
                    squad.enter(Stage::Study, clock);
                    squad.ready_at = clock + 4.0 + rng.unit() * 5.0;
                }
            }
            Stage::Study => {
                let front = field.at(side, squad.front, squad.lane);
                squad.focus = weakest(army, &foes, front, 10.0);
                if may_engage
                    && let Some(plan) = plan(squad, army, &foes, front, clock, &ready, &mut rng)
                {
                    squad.point = plan.point;
                    squad.initiators = plan.initiators;
                    squad.engage = tally.engages.len();
                    squad.enter(Stage::Dive, clock);
                    army.turn = Some(side.other());
                    army.engaged_at = clock;
                    tally.engages.push(Engage::new(
                        side,
                        index,
                        squad.point,
                        clock,
                        squad.initiators.len(),
                    ));
                }
            }
            Stage::Dive => {
                // The pull is on its way: everybody else throws on it.
                let is_opened = squad.initiators.iter().any(|&it| {
                    matches!(
                        army.seen[it].casting,
                        Some(SpellId::RunicTidalPull | SpellId::RunicGrip)
                    ) || army.seen[it].is_alive
                        && !has(&ready, army.minds[it].entity, Purpose::Engage)
                });
                if is_opened || waited >= DIVE_AT_MOST {
                    squad.enter(Stage::Bomb, clock);
                    tally.engages[squad.engage].landed = Some(clock);
                    landed.push((side.other(), squad.point));
                } else if let Some(middle) = middle_of(army, &foes, squad.point, 4.0) {
                    squad.point = middle;
                }
                squad.focus = weakest(army, &foes, squad.point, 5.0);
            }
            Stage::Bomb => {
                if waited >= BOMB {
                    squad.enter(Stage::Collapse, clock);
                    squad.focus = weakest(army, &foes, squad.point, 5.0);
                }
            }
            Stage::Collapse => {
                let is_gone = squad.focus.is_none_or(|it| {
                    !army.seen[it].is_alive || army.seen[it].at.distance(squad.point) > 9.0
                });
                if is_gone {
                    squad.focus = weakest(army, &foes, squad.point, 6.0);
                }
                if waited >= COLLAPSE || (is_gone && squad.focus.is_none() && waited > 1.5) {
                    squad.enter(Stage::Retreat, clock);
                }
            }
            Stage::Retreat => {
                squad.focus = None;
                if waited >= RETREAT {
                    squad.enter(Stage::Study, clock);
                    squad.ready_at = clock + 3.0;
                }
            }
        }
        squad.guide = guide(squad, army, &ready);
        squad.hex = hex(squad, army, &foes, &dives, &ready);
    }
    for (side, point) in landed {
        answer(army, side, point, clock, &ready);
    }
    army.squads = squads;
    // With one squad a side, everybody stays in the rhythm.
    if army.squads.len() > 2 {
        flank(army, clock, &mut rng);
    }
}

/// A squad with few people left goes with the others of its side.
fn join_the_few(army: &mut Army, squads: &mut [Squad]) {
    let living = |army: &Army, squad: &Squad| {
        squad
            .members
            .iter()
            .filter(|&&it| army.seen[it].is_alive)
            .count()
    };
    for index in 0..squads.len() {
        let count = living(army, &squads[index]);
        if count == 0 || count > 4 {
            continue;
        }
        let side = squads[index].side;
        let lane = squads[index].lane;
        let host = (0..squads.len())
            .filter(|&it| it != index && squads[it].side == side && living(army, &squads[it]) > 4)
            .min_by(|&a, &b| {
                (squads[a].lane - lane)
                    .abs()
                    .total_cmp(&(squads[b].lane - lane).abs())
            });
        if let Some(host) = host {
            let moved = std::mem::take(&mut squads[index].members);
            for &it in &moved {
                army.minds[it].squad = host;
            }
            squads[host].members.extend(moved);
        }
    }
}

/// The front steps forward and back at the edge of reach, and the squad follows
/// the enemies in front of it.
fn march(
    squad: &mut Squad,
    army: &Army,
    field: &Field,
    foes: &[(usize, f32, f32)],
    clock: f32,
    seconds: f32,
    is_taking: bool,
) {
    let anchor = field.at(squad.side, squad.front, squad.lane);
    let mut near: Vec<_> = foes.to_vec();
    near.sort_by(|a, b| {
        let away = |it: usize| army.seen[it].at.distance_squared(anchor);
        away(a.0).total_cmp(&away(b.0))
    });
    near.truncate(10);
    let across = near.iter().map(|(.., across)| across).sum::<f32>() / near.len() as f32;
    let wanted = across * 0.75 + squad.home * 0.25;
    squad.lane += (wanted - squad.lane) * seconds * 0.35;
    // Who is engaged holds its ground: the tanks stay between the enemy and the
    // back line, and take the clap.
    if squad.stage == Stage::Formation || (is_taking && squad.stage == Stage::Study) {
        return;
    }
    // The nearest of the enemies still in front, not counting who went through.
    let mut ahead: Vec<f32> = near
        .iter()
        .map(|(_, forward, _)| *forward)
        .filter(|forward| *forward > squad.front - 2.0)
        .collect();
    ahead.sort_by(f32::total_cmp);
    let enemy = ahead
        .get(2.min(ahead.len().saturating_sub(1)))
        .copied()
        .unwrap_or_else(|| near[0].1);
    // After a while both sides lose patience, so that the battle ends.
    let patience = ((clock - 130.0) / 15.0).clamp(0.0, 6.0);
    let gap = match squad.stage {
        Stage::Study => GAP + 1.8 * (clock * 1.3 + squad.dance).sin() - patience,
        Stage::Retreat => GAP + 3.0 - patience,
        Stage::Dive | Stage::Bomb => 3.0,
        Stage::Collapse => 1.0,
        Stage::Formation => GAP,
    };
    let wanted = (enemy - gap).clamp(-17.0, 22.0);
    let pace = if squad.stage.is_engaged() {
        PACE * 1.8
    } else {
        PACE
    };
    squad.front += (wanted - squad.front).clamp(-pace * seconds, pace * seconds);
}

struct Plan {
    point: Vec2,
    initiators: Vec<usize>,
}

/// Whether to go in now, on whom and with whom. It waits for the tanks who
/// engage and for the area spells of those who do damage.
fn plan(
    squad: &Squad,
    army: &Army,
    foes: &[(usize, f32, f32)],
    anchor: Vec2,
    clock: f32,
    ready: &Ready,
    rng: &mut Rng,
) -> Option<Plan> {
    if clock < squad.ready_at || rng.unit() > 0.35 {
        return None;
    }
    let patience = (clock - army.engaged_at.max(squad.ready_at) - RHYTHM).max(0.0);
    let is_late = patience > LATE || (army.engaged_at == 0.0 && clock > squad.ready_at + LATE);
    if loaded(army, squad, ready) < 0.7 && !is_late {
        return None;
    }

    let first = foes
        .iter()
        .map(|(_, forward, _)| *forward)
        .fold(f32::MAX, f32::min);
    let mut best: Option<(f32, Vec2)> = None;
    for &(it, forward, _) in foes {
        let at = army.seen[it].at;
        if at.distance(anchor) > 16.0 || forward > first + DEEPEST {
            continue;
        }
        let mut score = 0.0;
        let mut middle = Vec2::ZERO;
        let mut count = 0;
        for &(other, ..) in foes {
            let seen = &army.seen[other];
            if seen.at.distance(at) <= 3.0 {
                middle += seen.at;
                count += 1;
                score += 1.0;
                // The hurt and the tired are worth more.
                score += if seen.fraction < 0.6 { 0.6 } else { 0.0 };
                score += if seen.mana < 0.25 { 0.3 } else { 0.0 };
            }
        }
        score -= at.distance(anchor) * 0.12;
        score -= (forward - first - FRONT_LINE).max(0.0) * 0.5;
        if best.is_none_or(|(found, _)| score > found) {
            best = Some((score, middle / count as f32));
        }
    }
    let (score, point) = best?;
    if score < 2.5 - patience * 0.4 {
        return None;
    }

    // The tanks made for it; when none can, whoever has a pull or a grip.
    let openers = |is_engager_only: bool| {
        let mut found: Vec<usize> = squad
            .members
            .iter()
            .copied()
            .filter(|&it| {
                let mind = &army.minds[it];
                army.seen[it].is_alive
                    && !mind.is_played
                    && mind.flank.is_none()
                    && (!is_engager_only || mind.build.is_engager)
                    && army.seen[it].fraction > 0.45
                    && army.seen[it].at.distance(point) < 15.0
                    && has(ready, mind.entity, Purpose::Engage)
            })
            .collect();
        found.sort_by(|&a, &b| {
            let away = |it: usize| army.seen[it].at.distance_squared(point);
            away(a).total_cmp(&away(b))
        });
        found.truncate(2);
        found
    };
    let mut initiators = openers(true);
    if initiators.is_empty() && is_late {
        initiators = openers(false);
    }
    (!initiators.is_empty()).then_some(Plan { point, initiators })
}

/// The members of a squad who can be told to cast something for this.
fn holders(squad: &Squad, army: &Army, purpose: Purpose, ready: &Ready) -> Vec<usize> {
    let members = squad.members.iter().copied();
    members
        .filter(|&it| {
            let mind = &army.minds[it];
            army.seen[it].is_alive
                && !mind.is_played
                && mind.flank.is_none()
                && has(ready, mind.entity, purpose)
        })
        .collect()
}

/// Who lays the corridor: as the squad goes in, or to get away when it was not
/// spent on the way there.
fn guide(squad: &Squad, army: &Army, ready: &Ready) -> Option<usize> {
    if !matches!(squad.stage, Stage::Dive | Stage::Retreat) {
        return None;
    }
    holders(squad, army, Purpose::Corridor, ready)
        .first()
        .copied()
}

/// Who throws the orb, and where: on the enemies who are coming in or, once our
/// own are inside, on the clump of those who cast and heal behind.
fn hex(
    squad: &Squad,
    army: &Army,
    foes: &[(usize, f32, f32)],
    dives: &[(Team, Vec2)],
    ready: &Ready,
) -> Option<(usize, Vec2)> {
    let holders = holders(squad, army, Purpose::Disrupt, ready);
    let nearest = |point: Vec2| {
        holders
            .iter()
            .map(|&it| (it, army.seen[it].at.distance(point)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|(_, away)| *away <= HEX)
            .map(|(it, _)| (it, point))
    };
    let coming = dives
        .iter()
        .filter(|(side, _)| *side != squad.side)
        .filter_map(|(_, at)| middle_of(army, foes, *at, 3.0))
        .find_map(nearest);
    coming.or_else(|| {
        matches!(squad.stage, Stage::Bomb | Stage::Collapse)
            .then(|| back_line(army, foes, squad.point))
            .flatten()
            .and_then(nearest)
    })
}

/// The middle of the most enemies who cast and heal standing together, near an
/// engage.
fn back_line(army: &Army, foes: &[(usize, f32, f32)], point: Vec2) -> Option<Vec2> {
    let fragile: Vec<Vec2> = foes
        .iter()
        .map(|(it, ..)| &army.seen[*it])
        .filter(|seen| seen.role.is_fragile() && !seen.is_frozen)
        .map(|seen| seen.at)
        .filter(|at| at.distance(point) <= BEHIND)
        .collect();
    let mut best: Option<(usize, Vec2)> = None;
    for at in &fragile {
        let clump: Vec<Vec2> = fragile
            .iter()
            .copied()
            .filter(|other| other.distance(*at) <= 3.0)
            .collect();
        // One alone is not worth it.
        if clump.len() >= 2 && best.is_none_or(|(count, _)| clump.len() > count) {
            let middle = clump.iter().sum::<Vec2>() / clump.len() as f32;
            best = Some((clump.len(), middle));
        }
    }
    best.map(|(_, middle)| middle)
}

/// The middle of the enemies near a point.
fn middle_of(army: &Army, foes: &[(usize, f32, f32)], point: Vec2, reach: f32) -> Option<Vec2> {
    let near: Vec<Vec2> = foes
        .iter()
        .map(|(it, ..)| army.seen[*it].at)
        .filter(|at| at.distance(point) <= reach)
        .collect();
    (!near.is_empty()).then(|| near.iter().sum::<Vec2>() / near.len() as f32)
}

/// The enemy to call: hurt, and really within reach.
fn weakest(army: &Army, foes: &[(usize, f32, f32)], point: Vec2, reach: f32) -> Option<usize> {
    let worth = |it: usize| {
        let seen = &army.seen[it];
        seen.health + seen.at.distance(point) * 120.0
    };
    foes.iter()
        .map(|(it, ..)| *it)
        // Who is in the ice is not worth a blow.
        .filter(|&it| !army.seen[it].is_frozen && army.seen[it].at.distance(point) <= reach)
        .min_by(|&a, &b| worth(a).total_cmp(&worth(b)))
}

/// In the larger battles a party of an outer squad goes around now and then.
fn flank(army: &mut Army, clock: f32, rng: &mut Rng) {
    for mind in &mut army.minds {
        if mind.flank.is_some_and(|(until, _)| clock >= until) {
            mind.flank = None;
        }
    }
    for side in Team::ALL {
        if clock < army.flank_at[side as usize] {
            continue;
        }
        let end: f32 = if rng.unit() < 0.5 { -1.0 } else { 1.0 };
        let squad = army
            .squads
            .iter()
            .filter(|squad| squad.side == side && squad.stage == Stage::Study)
            .max_by(|a, b| (a.lane * end).total_cmp(&(b.lane * end)));
        let Some(squad) = squad else {
            continue;
        };
        let healthy = |party: u32| {
            squad
                .members
                .iter()
                .filter(|&&it| army.minds[it].party == party)
                .filter(|&&it| army.seen[it].fraction > 0.6)
                .count()
        };
        let party = squad
            .members
            .iter()
            .map(|&it| army.minds[it].party)
            .find(|&party| healthy(party) >= 4);
        let Some(party) = party else {
            continue;
        };
        for mind in &mut army.minds {
            if mind.side == side && mind.party == party && !mind.is_played {
                mind.flank = Some((clock + FLANK, end));
            }
        }
        army.flank_at[side as usize] = clock + 28.0 + rng.unit() * 14.0;
    }
}

/// What the caller of a side is doing, in a few words.
pub fn report(army: &Army, side: Team) -> String {
    let squads = army.squads.iter().filter(|squad| {
        squad.side == side && squad.members.iter().any(|&it| army.seen[it].is_alive)
    });
    let engaged = squads.clone().find(|squad| squad.stage.is_engaged());
    let mut words = if let Some(squad) = engaged {
        let what = if squad.stage == Stage::Collapse {
            "Addosso"
        } else {
            "Ingaggio"
        };
        format!("{what} {}", squad.place())
    } else if squads.clone().any(|squad| squad.stage == Stage::Formation) {
        "Schieramento".to_owned()
    } else if squads.clone().all(|squad| squad.stage == Stage::Retreat) {
        "Ripiego".to_owned()
    } else if army.claps[side as usize].is_some() {
        "Difesa".to_owned()
    } else if army.turn == Some(side) {
        "Prepara l'ingaggio".to_owned()
    } else {
        "Studio".to_owned()
    };
    if army
        .minds
        .iter()
        .enumerate()
        .any(|(it, mind)| mind.side == side && mind.flank.is_some() && army.seen[it].is_alive)
    {
        words.push_str(" · aggiramento");
    }
    words
}
