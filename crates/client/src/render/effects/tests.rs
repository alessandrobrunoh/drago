use std::f32::consts::TAU;

use bevy::prelude::*;

use super::stage::{arrow_frame, flight_time, swing};
use crate::{combat::spells::SpellId, render::frames};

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
