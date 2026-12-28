use std::f32::consts::TAU;

use bevy::prelude::*;

use super::{
    FLIGHT_HEIGHT, live,
    spells::attack_picture,
    stage::{arrow_frame, flight_time, swing},
};
use crate::{
    combat::{
        cast::{ActiveSpell, LockedAim},
        projectile,
        spells::SpellId,
    },
    items::catalog::{ItemId, Slot},
    render::frames,
    world::{
        grid::{Arena, Map},
        iso::to_screen,
    },
};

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
fn arrows_turn_clockwise_from_the_right() {
    assert_eq!(arrow_frame(Vec2::X), 0);
    assert_eq!(arrow_frame(Vec2::NEG_Y), 4);
    assert_eq!(arrow_frame(Vec2::NEG_X), 8);
    assert_eq!(arrow_frame(Vec2::Y), 12);
}

#[test]
fn every_direction_has_its_swing() {
    for step in 0..64 {
        let way = Vec2::from_angle(step as f32 / 64.0 * TAU);
        assert_eq!(swing(SpellId::Slash, way).len(), 6);
        assert_eq!(swing(SpellId::Claw, way).len(), 6);
    }
    assert_eq!(swing(SpellId::Slash, Vec2::Y)[0], frames::SWINGS[0][24]);
}

#[test]
fn only_arrows_and_orbs_arrive_late() {
    let far = Vec2::new(300.0, 0.0);
    assert!(flight_time(SpellId::Arrow, Vec2::ZERO, far) > 0.1);
    assert_eq!(flight_time(SpellId::Slash, Vec2::ZERO, far), 0.0);
    assert_eq!(flight_time(SpellId::StunningBlow, Vec2::ZERO, far), 0.0);
}

fn active(spell: SpellId, direction: Vec2) -> ActiveSpell {
    ActiveSpell {
        caster: Entity::PLACEHOLDER,
        spell,
        rune: None,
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

#[test]
fn each_projectile_follows_the_rules_and_stops_at_range() {
    let map = plain();
    for spell in SpellId::ALL {
        let def = spell.def();
        let Some((speed, _)) = projectile::flight(def) else {
            continue;
        };
        for direction in projectile::directions(def, Vec2::Y) {
            let mut active = active(spell, direction);
            assert_eq!(flight_time(spell, Vec2::ZERO, Vec2::X), 0.0);
            for part in [0.0, 0.4, 0.95] {
                active.elapsed = part * def.range / speed;
                let picture = live::missile(&map, &active).unwrap();
                let at = picture.transform.translation.truncate();
                let ground = projectile::position_at(&active, active.elapsed);
                assert_eq!(at, to_screen(ground) + Vec2::Y * FLIGHT_HEIGHT);
            }
            active.elapsed = def.range / speed + 0.01;
            assert!(live::missile(&map, &active).is_none());
        }
    }
}

#[test]
fn every_spell_has_art_and_persistent_spells_have_live_pictures() {
    let map = plain();
    for spell in SpellId::ALL {
        let def = spell.def();
        // Wild.
        for frame in &frames::IMPACTS[super::stage::effect_row(def.look)] {
            assert!(frame.w > 0 && frame.h > 0);
        }
        // Each cut of the tide and each volley of nails is drawn by its own step.
        let is_beaten = matches!(spell, SpellId::MoonTide | SpellId::NailStorm);
        if def.is_channelled() && !is_beaten
            || matches!(
                spell,
                SpellId::FireWall
                    | SpellId::FirePool
                    | SpellId::HolyCircle
                    | SpellId::ProtectionCircle
                    | SpellId::Glade
                    | SpellId::Swarm
                    | SpellId::FairyRing
                    // Weight.
                    | SpellId::BrokenGround
                    // Ambush.
                    | SpellId::AcidVial
                    // Forge.
                    | SpellId::Pavise
                    | SpellId::EmberMantle
                    // Tailor.
                    | SpellId::RuneLining
                    | SpellId::Caltrops
                    | SpellId::SmokeScreen
                    | SpellId::DewTrail
                    | SpellId::StaticSteps
                    // Armorer.
                    | SpellId::Furrow
                    // Dawn.
                    | SpellId::Snowfall
                    // Wild.
                    | SpellId::BlackMist
                    | SpellId::Moss
            )
        {
            let mut pictures = Vec::new();
            live::ground(
                &map,
                &mut pictures,
                &active(spell, Vec2::X),
                Vec2::ZERO,
                0.0,
            );
            assert!(!pictures.is_empty(), "{spell:?}");
        }
    }
}

#[test]
fn every_weapon_has_an_attack_picture() {
    for item in ItemId::ALL {
        if matches!(item.def().slot, Some(Slot::Weapon)) {
            let attack = item.def().attack.unwrap();
            let frames = attack_picture(attack, Vec2::X);
            assert!(!frames.is_empty(), "{item:?}");
            assert!(frames.iter().all(|frame| frame.w > 0 && frame.h > 0));
        }
    }
}
