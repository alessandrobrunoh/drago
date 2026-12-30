//! Which areas are shown on the ground, and how strongly.

use bevy::prelude::*;

use super::{Signal, look_color};
use crate::{
    actors::ActorKind,
    battle::{Battle, Team},
    combat::{
        cast::{Aim, LockedAim, lock_aim, step_area},
        definition::{EffectKind, Motion, Shape, Side, SpellDef, Targeting},
        projectile,
        shapes::Area,
        shove::arrival,
        spells::StatusId,
    },
    config::{BASE_RADIUS, CITY_RADIUS, TOWER_RADIUS},
    render::battle::team_light,
    world::{grid::Map, island::ISLAND},
};

pub(super) const DANGER: LinearRgba = LinearRgba::new(0.86, 0.06, 0.03, 1.0);

/// Around what helps, as long as it comes from a friend.
const HELP: LinearRgba = LinearRgba::new(0.25, 0.9, 0.3, 1.0);

/// A tower that belongs to nobody, and one that both teams want.
const NEUTRAL: LinearRgba = LinearRgba::new(0.75, 0.72, 0.65, 1.0);

const CONTESTED: LinearRgba = LinearRgba::new(1.0, 0.55, 0.05, 1.0);

const PREVIEW: LinearRgba = LinearRgba::new(0.35, 0.72, 1.0, 1.0);

pub(super) const TARGET: LinearRgba = LinearRgba::new(1.0, 0.3, 0.12, 1.0);

pub(super) const SELECTED: LinearRgba = LinearRgba::new(0.95, 0.9, 0.7, 1.0);

/// Around an animal that waits for its player.
pub(super) const WAITING: LinearRgba = LinearRgba::new(0.45, 0.85, 0.3, 1.0);

/// Around the city, where nobody can be hurt.
const SAFE: LinearRgba = LinearRgba::new(0.4, 0.95, 0.75, 1.0);

const OUT_OF_RANGE: LinearRgba = LinearRgba::new(0.45, 0.45, 0.5, 1.0);

/// Radius of the ring under a single target.
pub(super) const RING: f32 = 0.62;

pub(super) fn circle(center: Vec2, radius: f32) -> Area {
    Area {
        shape: Shape::Circle { radius },
        origin: center,
        direction: Vec2::X,
    }
}

/// The border of the city, when it can be on the screen.
pub(super) fn add_safe_zone(signals: &mut Vec<Signal>, map: &Map, from: Vec2) {
    /// Tiles from the player to the corners of the screen, at most.
    const SIGHT: f32 = 16.0;
    let Some(city) = map.city else {
        return;
    };
    if (from.distance(city.center) - CITY_RADIUS).abs() < SIGHT {
        signals.push(Signal {
            area: circle(city.center, CITY_RADIUS),
            color: SAFE,
            inside: None,
            fill: 0.0,
            border: 0.8,
            progress: 0.0,
        });
    }
}

/// Bases, and the circles where towers are taken. The color inside a circle
/// grows with the capture.
pub(super) fn add_battlefield(signals: &mut Vec<Signal>, battle: &Battle) {
    for team in Team::ALL {
        signals.push(Signal {
            area: circle(team.base(), BASE_RADIUS),
            color: team_light(team),
            inside: None,
            fill: 0.12,
            border: 0.9,
            progress: 0.0,
        });
    }
    for (tower, spot) in battle.towers.iter().zip(ISLAND.towers) {
        let holder = if tower.hold > 0.0 {
            Team::Blue
        } else {
            Team::Red
        };
        signals.push(Signal {
            area: circle(spot, TOWER_RADIUS),
            color: team_light(holder),
            inside: None,
            fill: 0.0,
            border: 0.0,
            progress: tower.hold.abs(),
        });
        let color = match tower.owner {
            _ if tower.is_contested => CONTESTED,
            Some(team) => team_light(team),
            None => NEUTRAL,
        };
        signals.push(Signal {
            area: circle(spot, TOWER_RADIUS),
            color,
            inside: None,
            fill: 0.08,
            border: 0.9,
            progress: 0.0,
        });
    }
}

/// A spell being cast or still running, with the steps it has left.
pub(super) struct Coming<'a> {
    pub(super) def: &'a SpellDef,
    /// Color of the inside, for the spells that take a rune.
    pub(super) rune: Option<LinearRgba>,
    pub(super) aim: &'a LockedAim,
    pub(super) caster: Vec2,
    pub(super) unit: Vec2,
    pub(super) next_step: usize,
    /// Seconds from the end of the cast, negative while casting.
    pub(super) elapsed: f32,
    /// Where a jump will end, when it is known: shown by the preview.
    pub(super) arrival: Option<Vec2>,
}

/// Before release the aim describes the whole fan; afterwards each missile
/// already has its own direction.
fn paths(
    def: &SpellDef,
    aim: &LockedAim,
    caster: Vec2,
    flight_time: Option<f32>,
    knows_arrival: bool,
    mut add: impl FnMut(Area),
) {
    if let Some((speed, width)) = projectile::flight(def) {
        let traveled = (flight_time.unwrap_or_default() * speed).clamp(0.0, def.range);
        let mut strip = |direction| {
            add(Area {
                shape: Shape::Line {
                    length: def.range - traveled,
                    width,
                },
                origin: aim.origin + direction * traveled,
                direction,
            });
        };
        if flight_time.is_some() {
            if traveled < def.range {
                strip(aim.direction);
            }
        } else {
            projectile::directions(def, aim.direction).for_each(strip);
        }
    }
    let radius = ActorKind::Player.def().radius;
    match def.motion {
        Some(Motion::Blink { distance }) if flight_time.is_none() && !knows_arrival => {
            add(circle(caster + aim.direction * distance, radius));
        }
        Some(Motion::Dash { distance, .. }) => {
            let traveled = (caster - aim.origin).dot(aim.direction).max(0.0);
            if traveled < distance {
                add(Area {
                    shape: Shape::Line {
                        length: distance - traveled,
                        width: radius * 2.0,
                    },
                    origin: caster,
                    direction: aim.direction,
                });
            }
        }
        _ => {}
    }
}

/// The color of the areas that defend, told by what they give: violet, gold,
/// steel blue and teal, to tell them apart in a crowd.
pub(super) fn zone_color(def: &SpellDef) -> Option<LinearRgba> {
    let colors = [
        (StatusId::Cowed, LinearRgba::new(0.55, 0.1, 0.75, 1.0)),
        (StatusId::Consecrated, LinearRgba::new(1.0, 0.78, 0.15, 1.0)),
        (StatusId::PhalanxGuard, LinearRgba::new(0.35, 0.6, 1.0, 1.0)),
        (StatusId::Steadfast, LinearRgba::new(0.1, 0.95, 0.75, 1.0)),
    ];
    def.effects().find_map(|effect| {
        let EffectKind::Apply(dose) = effect.kind else {
            return None;
        };
        let found = colors.iter().find(|(status, _)| status.def() == dose.def);
        found.map(|&(_, color)| color)
    })
}

impl Coming<'_> {
    /// Adds each different area once: steps repeated in the same place overlap.
    pub(super) fn add(&self, signals: &mut Vec<Signal>, is_friend: bool, is_casting: bool) {
        // A defence has its own color, the same for both sides. It goes under
        // everything else, not to hide a warning.
        if let Some(color) = zone_color(self.def) {
            self.areas(is_casting, |area, _| {
                let signal = Signal {
                    area,
                    color,
                    inside: None,
                    fill: 0.06,
                    border: 0.9,
                    progress: 0.0,
                };
                signals.insert(0, signal);
            });
            return;
        }
        // Whatever opponents cast to hurt is a danger, players included.
        let (color, strength) = if !is_friend && self.def.affects(Side::Hostile) {
            (DANGER, 1.0)
        } else if self.rune.is_some() && is_friend && self.def.affects(Side::Allied) {
            (HELP, 0.8)
        } else if let Some(color) = self.rune {
            (color, 0.7)
        } else {
            (look_color(self.def.look), 0.55)
        };
        self.areas(is_casting, |area, progress| {
            signals.push(Signal {
                area,
                color,
                inside: self.rune,
                fill: 0.16 * strength,
                border: 0.85 * strength,
                progress: progress * strength,
            });
        });
    }

    /// What the caster still has to move before a step, or the area would be shown
    /// where it leaves instead of where it arrives.
    fn ahead(&self, step_at: f32, is_casting: bool) -> Vec2 {
        let way = self.aim.direction;
        match self.def.motion {
            Some(Motion::Blink { distance }) if is_casting => way * distance,
            Some(Motion::Dash { distance, time }) => {
                let traveled = (self.caster - self.aim.origin).dot(way).max(0.0);
                let planned = distance * (step_at / time).min(1.0);
                way * (planned - traveled).max(0.0)
            }
            _ => Vec2::ZERO,
        }
    }

    /// What stays on the ground is shown for as long as it does, even when it
    /// has already done all that it had to.
    fn first_step(&self, is_casting: bool) -> usize {
        let count = self.def.steps.len();
        let stays = self.def.toggle.is_some()
            || self.elapsed < self.def.area_duration
            || zone_color(self.def).is_some();
        if stays && !is_casting {
            self.next_step.min(count.saturating_sub(1))
        } else {
            self.next_step.min(count)
        }
    }

    fn areas(&self, is_casting: bool, mut add: impl FnMut(Area, f32)) {
        paths(
            self.def,
            self.aim,
            self.caster,
            (!is_casting).then_some(self.elapsed),
            self.arrival.is_some(),
            |area| add(area, 0.0),
        );
        if let Some(at) = self.arrival {
            add(circle(at, ActorKind::Player.def().radius), 0.0);
        }
        // A wave lights the ground on its own, without what is sheltered from it:
        // see `render/dungeons/dead_dragon.rs`.
        if projectile::flight(self.def).is_some() || projectile::front(self.def, 0.0).is_some() {
            return;
        }
        if let Some(trail) = &self.def.trail
            && let Some(step) = self.def.steps.first()
            && !is_casting
            && (step.at..step.at + trail.duration).contains(&self.elapsed)
        {
            let area = step_area(self.def, step, self.aim, self.caster, self.unit);
            let shape = trail.shape;
            add(Area { shape, ..area }, 0.0);
        }
        let mut seen: Vec<Area> = Vec::new();
        for step in &self.def.steps[self.first_step(is_casting)..] {
            if step.shape == Shape::Contact {
                continue;
            }
            let caster = self
                .arrival
                .unwrap_or_else(|| self.caster + self.ahead(step.at, is_casting));
            let mut area = step_area(self.def, step, self.aim, caster, self.unit);
            if area.shape == Shape::Unit {
                area.shape = Shape::Circle { radius: RING };
            }
            if seen.contains(&area) {
                continue;
            }
            seen.push(area);
            let total = self.def.cast_time + step.at;
            let progress = 1.0 - (step.at - self.elapsed) / total.max(0.01);
            // An area already hit once stays lit until its last step.
            let is_repeated = !is_casting && (self.next_step > 0 || self.def.toggle.is_some());
            if is_repeated && step.offset == (0.0, 0.0) {
                add(area, 0.0);
            } else {
                add(area, progress.clamp(0.0, 1.0));
            }
        }
    }
}

/// Range and area of the spell being aimed. `point` is that of the aim, which is
/// not always under the mouse.
pub(super) fn add_preview(
    signals: &mut Vec<Signal>,
    def: &SpellDef,
    from: Vec2,
    point: Vec2,
    unit: Option<Vec2>,
    anchor: Option<Vec2>,
    // What a jump needs to find where it ends.
    jumper: Option<(&Map, Vec2)>,
) {
    if def.range > 0.0 && def.targeting != Targeting::Direction {
        signals.push(Signal {
            area: circle(from, def.range),
            color: PREVIEW,
            inside: None,
            fill: 0.05,
            border: 0.4,
            progress: 0.0,
        });
    }
    if let Targeting::Unit(_) = def.targeting {
        let (center, color) = match unit {
            Some(center) => (center, PREVIEW),
            None => (point, OUT_OF_RANGE),
        };
        signals.push(Signal {
            area: circle(center, RING),
            color,
            inside: None,
            fill: 0.3,
            border: 1.0,
            progress: 0.0,
        });
        return;
    }
    // With two points, the mouse only turns the area once the first is chosen.
    let anchor = anchor.filter(|_| def.targeting == Targeting::TwoPoints);
    let facing = jumper.map_or(Vec2::X, |(_, facing)| facing);
    let aim = lock_aim(
        def,
        from,
        facing,
        Aim {
            point: anchor.unwrap_or(point),
            second_point: anchor.map(|_| point),
            unit: None,
        },
    );
    let preview = Coming {
        def,
        rune: None,
        aim: &aim,
        caster: from,
        unit: from,
        next_step: 0,
        elapsed: -def.cast_time,
        arrival: def
            .motion
            .zip(jumper)
            .and_then(|(motion, (map, facing))| arrival(map, from, aim.direction, facing, motion)),
    };
    preview.areas(true, |area, _| {
        signals.push(Signal {
            area,
            color: PREVIEW,
            inside: None,
            fill: 0.26,
            border: 0.95,
            progress: 0.0,
        });
    });
}
