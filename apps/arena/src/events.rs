//! What happened in a step, for sounds, numbers and effects. Part of it the
//! rules say, the rest is found by comparing with the step before.

use std::collections::BTreeMap;

use bevy::{
    ecs::message::{MessageCursor, Messages},
    prelude::*,
};
use drago_clash::{army::Army, tally::Tally};
use drago_rules::{
    actors::{Facing, Position},
    combat::{
        cast::{ActiveSpell, Casting, CombatEvent, LockedAim, step_area},
        damage::{Dead, Died},
        definition::{Delivery, Shape, SpellDef, TrailOrigin, Trigger},
        effects::Cause,
        fight::Blow,
        projectile::{Missile, flight},
        shapes::Area,
        spells::SpellId,
        status::id_of,
    },
};
use serde::Serialize;

use crate::{
    battle::People,
    info::{Outline, Point, rune_of, status_number},
};

/// Areas that last less than this many seconds are only a blow.
const SHORTEST: f32 = 0.05;

/// `SimEvent` of the page.
#[derive(Clone, Debug, Serialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Event {
    Cast {
        who: usize,
        spell: usize,
        time: f32,
        at: Point,
        dir: Point,
        shape: Outline,
    },
    Released {
        who: usize,
        spell: usize,
    },
    Interrupted {
        who: usize,
        spell: usize,
    },
    Step {
        who: usize,
        spell: usize,
        at: Point,
        dir: Point,
        shape: Outline,
    },
    Zone {
        id: u32,
        who: usize,
        spell: usize,
        at: Point,
        dir: Point,
        shape: Outline,
        time: f32,
        follows: bool,
    },
    Missile {
        id: u32,
        who: usize,
        spell: usize,
        from: Point,
        dir: Point,
        speed: f32,
        range: f32,
        width: f32,
    },
    Gone {
        id: u32,
    },
    Burst {
        who: usize,
        at: Point,
        radius: f32,
    },
    Attack {
        who: usize,
        target: usize,
    },
    Damage {
        who: Option<usize>,
        target: usize,
        amount: f32,
        spell: Option<usize>,
    },
    Absorbed {
        target: usize,
        amount: f32,
    },
    Heal {
        who: Option<usize>,
        target: usize,
        amount: f32,
    },
    Mana {
        target: usize,
        amount: f32,
    },
    Shoved {
        target: usize,
    },
    Status {
        target: usize,
        status: usize,
    },
    Cleansed {
        target: usize,
    },
    Purged {
        target: usize,
    },
    Died {
        who: usize,
        by: Option<usize>,
    },
    Refused {
        slot: Option<usize>,
        text: &'static str,
    },
}

/// Which part of a spell is on the ground: a spell can leave a trail next to its
/// own area, and they end apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
enum Part {
    Body,
    Trail,
}

type Spells = QueryState<(Entity, &'static ActiveSpell, Has<Missile>)>;

/// What it remembers from one step to the next.
pub struct Watch {
    combat: MessageCursor<CombatEvent>,
    blows: MessageCursor<Blow>,
    deaths: MessageCursor<Died>,
    spells: Spells,
    /// What each one was casting, and since when.
    casting: Vec<Option<(SpellId, f32)>>,
    shown: Shown,
}

/// What the page has on the ground or in the air, with the number it knows.
#[derive(Default)]
struct Shown {
    numbers: BTreeMap<(Entity, Part), u32>,
    last: u32,
}

impl Shown {
    /// Tells the page about something, only the first time it is seen.
    fn show(
        &mut self,
        key: (Entity, Part),
        out: &mut Vec<Event>,
        event: impl FnOnce(u32) -> Event,
    ) {
        if !self.numbers.contains_key(&key) {
            self.last += 1;
            self.numbers.insert(key, self.last);
            out.push(event(self.last));
        }
    }

    /// Tells which ones are no longer among these.
    fn keep(&mut self, present: &[(Entity, Part)], out: &mut Vec<Event>) {
        self.numbers.retain(|key, id| {
            let stays = present.contains(key);
            if !stays {
                out.push(Event::Gone { id: *id });
            }
            stays
        });
    }
}

impl Watch {
    pub fn new(world: &mut World, people: usize) -> Self {
        Self {
            combat: default(),
            blows: default(),
            deaths: default(),
            spells: world.query(),
            casting: vec![None; people],
            shown: default(),
        }
    }

    pub fn look(&mut self, world: &World, people: &People, out: &mut Vec<Event>) {
        self.look_at_casts(world, people, out);
        // The events do not say who heals, the blows of the same step do.
        let mut cures: Vec<(Entity, Entity)> = self
            .blows
            .read(world.resource::<Messages<Blow>>())
            .filter(|blow| blow.restored > 0.0)
            .map(|blow| (blow.author, blow.target))
            .collect();
        let combat = world.resource::<Messages<CombatEvent>>();
        out.extend(
            self.combat
                .read(combat)
                .filter_map(|event| translate(event, world, people, &mut cures)),
        );
        self.look_at_spells(world, people, out);
        let stats = &world.resource::<Tally>().stats;
        let deaths = world.resource::<Messages<Died>>();
        out.extend(self.deaths.read(deaths).filter_map(|Died(who)| {
            let who = people.number(*who)?;
            Some(Event::Died {
                who,
                by: stats[who].last,
            })
        }));
    }

    /// The warnings of the casts that have just begun.
    fn look_at_casts(&mut self, world: &World, people: &People, out: &mut Vec<Event>) {
        for (who, &entity) in people.all.iter().enumerate() {
            let casting = world
                .get::<Casting>(entity)
                .filter(|_| world.get::<Dead>(entity).is_none());
            let before = self.casting[who];
            self.casting[who] = casting.map(|casting| (casting.spell, casting.elapsed));
            let Some(casting) = casting else {
                continue;
            };
            // The same spell again starts from less than where it was.
            if before.is_some_and(|(spell, elapsed)| {
                spell == casting.spell && casting.elapsed > elapsed
            }) {
                continue;
            }
            let def = casting.spell.runic_def(casting.rune);
            let Some(spell) = people.catalog.find(casting.spell, casting.rune) else {
                continue;
            };
            let at = position(world, entity).unwrap_or(casting.aim.origin);
            out.push(Event::Cast {
                who,
                spell,
                time: casting.remaining(),
                at: aimed_at(world, def, 0, &casting.aim, at).to_array(),
                dir: casting.aim.direction.to_array(),
                shape: Outline::of(def),
            });
        }
    }

    /// What flies and what stays on the ground: the new ones, and those that are
    /// over.
    fn look_at_spells(&mut self, world: &World, people: &People, out: &mut Vec<Event>) {
        let Self { spells, shown, .. } = self;
        let mut present = Vec::new();
        for (entity, active, is_missile) in spells.iter(world) {
            let def = active.spell.runic_def(active.rune);
            let (Some(who), Some(spell)) = (
                people.number(active.caster),
                people.catalog.find(active.spell, active.rune),
            ) else {
                continue;
            };
            let at = position(world, active.caster).unwrap_or(active.aim.origin);
            let dir = active.aim.direction.to_array();
            if let Some((speed, width)) = flight(def).filter(|_| is_missile) {
                present.push((entity, Part::Body));
                shown.show((entity, Part::Body), out, |id| Event::Missile {
                    id,
                    who,
                    spell,
                    from: active.aim.origin.to_array(),
                    dir,
                    speed,
                    range: def.range,
                    width,
                });
                continue;
            }
            if let Some((shape, left)) = body(def, active) {
                present.push((entity, Part::Body));
                shown.show((entity, Part::Body), out, |id| Event::Zone {
                    id,
                    who,
                    spell,
                    at: aimed_at(world, def, active.next_step, &active.aim, at).to_array(),
                    dir,
                    shape,
                    time: left,
                    follows: !is_missile && def.follows_caster(),
                });
            }
            if let Some(trail) = def.trail.filter(|_| active.trail.is_some()) {
                present.push((entity, Part::Trail));
                let facing = world.get::<Facing>(active.caster).map(|facing| facing.0);
                let (origin, direction) = match trail.origin {
                    _ if trail.follows_caster => (at, facing.unwrap_or(active.aim.direction)),
                    TrailOrigin::Caster => (active.aim.origin, active.aim.direction),
                    TrailOrigin::Target => (unit(world, &active.aim), active.aim.direction),
                    TrailOrigin::Step(step) => (
                        aimed_at(world, def, step, &active.aim, at),
                        active.aim.direction,
                    ),
                };
                shown.show((entity, Part::Trail), out, |id| Event::Zone {
                    id,
                    who,
                    spell,
                    at: (origin + Vec2::from(trail.offset)).to_array(),
                    dir: direction.to_array(),
                    shape: trail.shape.into(),
                    time: trail.duration,
                    follows: trail.follows_caster,
                });
            }
        }
        shown.keep(&present, out);
    }
}

/// Shape and seconds left of the area of a spell, its trail apart. Missing for
/// what strikes once, or has no place on the ground.
fn body(def: &SpellDef, active: &ActiveSpell) -> Option<(Outline, f32)> {
    if let Delivery::Wave { speed } = def.delivery {
        let time = def.range / speed - active.elapsed;
        return Some((Outline::of(def), time.max(0.0)));
    }
    // The steps still to come, or the last for what stays after it.
    let step = def.steps.get(active.next_step).or(def.steps.last())?;
    if matches!(step.shape, Shape::Unit | Shape::Contact) {
        return None;
    }
    let left = match (def.toggle, def.trigger) {
        (Some(toggle), _) => toggle.duration,
        (None, Trigger::FirstEligible { timeout, .. }) => timeout - active.elapsed,
        (None, Trigger::Timed) => def.duration().max(def.area_duration) - active.elapsed,
    };
    // Who switches it off says when a toggle is over.
    (left > SHORTEST || def.toggle.is_some()).then(|| (step.shape.into(), left))
}

/// Center of a step of a spell: what flies starts from who throws it.
fn aimed_at(world: &World, def: &SpellDef, step: usize, aim: &LockedAim, caster: Vec2) -> Vec2 {
    match def.delivery {
        Delivery::Projectile { .. } | Delivery::Wave { .. } => aim.origin,
        Delivery::Area => def
            .steps
            .get(step)
            .or(def.steps.last())
            .map_or(caster, |step| {
                let Area { origin, .. } = step_area(def, step, aim, caster, unit(world, aim));
                origin
            }),
    }
}

/// Where the aimed character is now, or the point that was aimed at.
fn unit(world: &World, aim: &LockedAim) -> Vec2 {
    aim.unit
        .and_then(|unit| position(world, unit))
        .unwrap_or(aim.point)
}

fn position(world: &World, who: Entity) -> Option<Vec2> {
    world.get::<Position>(who).map(|position| position.0)
}

/// Missing for what the page has no name for. Each heal takes its author from
/// `cures`, authors and targets in the order of the heals.
fn translate(
    event: &CombatEvent,
    world: &World,
    people: &People,
    cures: &mut Vec<(Entity, Entity)>,
) -> Option<Event> {
    let number = |who: Entity| people.number(who);
    Some(match *event {
        CombatEvent::Released {
            caster,
            spell,
            rune,
        } => Event::Released {
            who: number(caster)?,
            spell: people.catalog.find(spell, rune)?,
        },
        CombatEvent::Interrupted {
            caster,
            spell,
            rune,
        } => Event::Interrupted {
            who: number(caster)?,
            spell: people.catalog.find(spell, rune)?,
        },
        CombatEvent::Step {
            caster,
            spell,
            rune,
            area,
            at,
            ..
        } => Event::Step {
            who: number(caster)?,
            spell: people.catalog.find(spell, rune)?,
            at: at.to_array(),
            dir: area.direction.to_array(),
            shape: area.shape.into(),
        },
        CombatEvent::Attacked { source, target } => Event::Attack {
            who: number(source)?,
            target: number(target)?,
        },
        CombatEvent::Damaged {
            source,
            cause,
            target,
            amount,
            ..
        } => {
            let who = source.and_then(number);
            let spell = match cause {
                Cause::Spell(spell) => who.and_then(|who| {
                    let rune = world.resource::<Army>().minds[who].build.rune;
                    people.catalog.find(spell, rune_of(spell, rune))
                }),
                Cause::Attack | Cause::Status(_) | Cause::Reflection => None,
            };
            Event::Damage {
                who,
                target: number(target)?,
                amount,
                spell,
            }
        }
        CombatEvent::Absorbed { target, amount } => Event::Absorbed {
            target: number(target)?,
            amount,
        },
        CombatEvent::Healed { target, amount } => {
            let cure = cures.iter().position(|(_, healed)| *healed == target);
            Event::Heal {
                who: cure.and_then(|cure| number(cures.remove(cure).0)),
                target: number(target)?,
                amount,
            }
        }
        CombatEvent::Restored { target, amount } => Event::Mana {
            target: number(target)?,
            amount,
        },
        CombatEvent::Burst { caster, at, radius } => Event::Burst {
            who: number(caster)?,
            at: at.to_array(),
            radius,
        },
        CombatEvent::Shoved { target } => Event::Shoved {
            target: number(target)?,
        },
        CombatEvent::StatusApplied { target, status } => Event::Status {
            target: number(target)?,
            status: status_number(id_of(status)?),
        },
        CombatEvent::Cleansed { target } => Event::Cleansed {
            target: number(target)?,
        },
        CombatEvent::Purged { target } => Event::Purged {
            target: number(target)?,
        },
    })
}
