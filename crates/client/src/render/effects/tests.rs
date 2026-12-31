use bevy::{ecs::system::SystemState, prelude::*};

use super::{
    brush::{Brush, CHEST},
    live::{self, Owner},
    runic,
    spells::{Happened, show_step},
    stage::{Stage, flight_time},
    swarm::Swarm,
    zones::is_zone,
};
use crate::{
    combat::{
        cast::{ActiveSpell, LockedAim, step_area},
        definition::Look,
        projectile,
        spells::SpellId,
    },
    items::catalog::{ItemId, Rune, Slot},
    render::scene::effects::Canvas,
    world::grid::{Arena, Map},
};

const RUNES: [Option<Rune>; 5] = [
    None,
    Some(Rune::Fire),
    Some(Rune::Stone),
    Some(Rune::Holy),
    Some(Rune::Arcane),
];

/// Flat ground, without mountains.
fn plain() -> Map {
    let arena = Arena {
        center: Vec2::splat(100.0),
        radius: 10.0,
        chest: Vec2::splat(100.0),
        exits: [Vec2::ZERO; 2],
    };
    Map::open(Vec2::splat(50.0), arena)
}

#[test]
fn only_arrows_and_orbs_arrive_late() {
    let far = Vec2::new(8.0, 0.0);
    assert!(flight_time(SpellId::Arrow, Vec2::ZERO, far) > 0.1);
    assert_eq!(flight_time(SpellId::Slash, Vec2::ZERO, far), 0.0);
    assert_eq!(flight_time(SpellId::StunningBlow, Vec2::ZERO, far), 0.0);
}

fn active(spell: SpellId, rune: Option<Rune>, direction: Vec2) -> ActiveSpell {
    ActiveSpell {
        caster: Entity::PLACEHOLDER,
        spell,
        rune,
        recast: 0,
        cast: 1,
        elapsed: 0.1,
        next_step: 0,
        trail: None,
        aim: LockedAim {
            origin: Vec2::new(4.0, 3.0),
            direction,
            point: Vec2::new(5.0, 6.0),
            unit: None,
        },
    }
}

const OWNER: Owner = Owner {
    at: Vec2::new(4.0, 3.0),
    heading: 0.0,
};

/// How much is painted: strokes and corners of the solid pieces.
fn painted(map: &Map, paint: impl FnOnce(&mut Brush)) -> usize {
    let mut canvas = Canvas::default();
    paint(&mut Brush {
        canvas: &mut canvas,
        map,
        now: 1.0,
    });
    canvas.strokes() + canvas.corners()
}

#[test]
fn each_projectile_follows_the_rules_and_stops_at_range() {
    let map = plain();
    for spell in SpellId::ALL {
        let def = spell.def();
        let Some((speed, _)) = projectile::flight(def) else {
            continue;
        };
        for direction in projectile::directions(def, Vec2::Y) {
            let mut active = active(spell, None, direction);
            assert_eq!(flight_time(spell, Vec2::ZERO, Vec2::X), 0.0);
            for part in [0.0, 0.4, 0.95] {
                active.elapsed = part * def.range / speed;
                let ground = projectile::position_at(&active, active.elapsed);
                let is_seen = painted(&map, |brush| {
                    let at = live::position(brush, &active).unwrap();
                    assert_eq!(at, Vec3::new(ground.x, CHEST, ground.y), "{spell:?}");
                    assert!(live::missile(brush, &active, OWNER));
                });
                assert!(is_seen > 0, "{spell:?}");
            }
            active.elapsed = def.range / speed + 0.01;
            let left = painted(&map, |brush| {
                assert!(!live::missile(brush, &active, OWNER));
            });
            assert_eq!(left, 0, "{spell:?}");
        }
    }
}

#[test]
fn what_lasts_is_seen_for_as_long_as_it_lasts() {
    let map = plain();
    for spell in SpellId::ALL {
        let def = spell.def();
        let is_lasting = def.is_channelled()
            || is_zone(spell)
            || matches!(
                spell,
                SpellId::FirePool
                    | SpellId::HolyCircle
                    | SpellId::ProtectionCircle
                    // Runes.
                    | SpellId::RunicHalo
                    | SpellId::RunicCircle
                    | SpellId::RunicBarrier
                    | SpellId::RunicSkyRain
                    | SpellId::RunicTrap
                    // Tailor.
                    | SpellId::RuneLining
                    | SpellId::Caltrops
                    | SpellId::SmokeScreen
                    | SpellId::DewTrail
                    | SpellId::StaticSteps
                    // Armorer.
                    | SpellId::Furrow
            );
        if !is_lasting {
            continue;
        }
        for rune in RUNES {
            let mut active = active(spell, rune, Vec2::X);
            for part in [0.05, 0.5, 0.9] {
                active.elapsed = part * def.duration().max(def.area_duration).max(1.0);
                let count = painted(&map, |brush| {
                    live::ground(brush, &active, OWNER, Vec3::Y);
                });
                assert!(count > 0, "{spell:?} {rune:?} at {part}");
            }
        }
    }
}

/// The runic shapes fit any area, but the other spells have their own.
#[test]
fn only_runic_spells_are_drawn_like_runic_ones() {
    let mut world = World::new();
    world.insert_resource(plain());
    world.init_resource::<Canvas>();
    world.init_resource::<Swarm>();
    let mut state = SystemState::<Stage>::new(&mut world);
    let mut stage = state.get_mut(&mut world).unwrap();
    for spell in SpellId::ALL.into_iter().filter(|spell| !spell.is_runic()) {
        let def = spell.def();
        let active = active(spell, None, Vec2::X);
        let aim = &active.aim;
        for step in def.steps {
            let area = step_area(def, step, aim, aim.origin, aim.point);
            let people = (Entity::PLACEHOLDER, area.origin);
            assert!(
                !runic::step(&mut stage, spell, None, &area, people, 0),
                "{spell:?}"
            );
        }
    }
}

/// Whatever a spell does is seen: at once, or in what stays on the ground.
#[test]
fn no_step_goes_unseen() {
    let mut world = World::new();
    world.insert_resource(plain());
    world.init_resource::<Canvas>();
    world.init_resource::<Swarm>();
    let mut state = SystemState::<Stage>::new(&mut world);
    for spell in SpellId::ALL {
        for rune in RUNES {
            let def = spell.runic_def(rune);
            let active = active(spell, rune, Vec2::X);
            let aim = &active.aim;
            *world.resource_mut::<Swarm>() = Swarm::default();
            for step in def.steps {
                let area = step_area(def, step, aim, aim.origin, aim.point);
                let mut stage = state.get_mut(&mut world).unwrap();
                let before = stage.swarm.len();
                let happened = Happened {
                    caster: Entity::PLACEHOLDER,
                    spell,
                    rune,
                    area,
                    from: aim.origin,
                    at: area.origin,
                    mouth: Vec3::Y,
                };
                show_step(&mut stage, happened);
                // The first of two blows only prepares the second one.
                let born = stage.swarm.len() - before;
                let stays = painted(&stage.map, |brush| {
                    let time = step.at + 0.1;
                    let active = ActiveSpell {
                        elapsed: time,
                        ..active
                    };
                    live::ground(brush, &active, OWNER, Vec3::Y);
                });
                assert!(born + stays > 0, "{spell:?} {rune:?} at {}", step.at);
            }
        }
    }
}

#[test]
fn every_weapon_has_an_attack_that_can_be_seen() {
    let map = plain();
    for item in ItemId::ALL {
        if matches!(item.def().slot, Some(Slot::Weapon)) {
            let attack = item.def().attack.unwrap();
            // The blades have the way of the cut, and the others throw something.
            if attack.look != Look::Slash {
                let count = painted(&map, |brush| {
                    live::orb(brush, attack.look, Vec3::Y, Vec2::X, 1.0, 0.1);
                });
                assert!(count > 0, "{item:?}");
            }
        }
    }
}
