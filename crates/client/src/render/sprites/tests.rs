use std::f32::consts::{FRAC_PI_4, TAU};

use bevy::prelude::*;

use super::{
    animate::{Visual, turn_between},
    clips::strike,
    view,
};
use crate::{actors::ActorKind, combat::spells::SpellId, world::iso::to_screen};

#[test]
fn views_follow_the_direction_on_the_screen() {
    for sector in 0..8 {
        let way = to_screen(Vec2::from_angle(sector as f32 * FRAC_PI_4));
        let (view, flip_x) = view(sector);
        // Views go from the front to the back, the mirrored ones look left.
        assert_eq!(flip_x, way.x < -1.0, "{sector}");
        match view {
            0 | 1 => assert!(way.y < -1.0, "{sector}"),
            2 => assert!(way.y.abs() < 1.0, "{sector}"),
            _ => assert!(way.y > 1.0, "{sector}"),
        }
    }
}

#[test]
fn a_turn_takes_the_short_way() {
    assert!((turn_between(0.1, TAU - 0.1) + 0.2).abs() < 1e-5);
    let mut visual = Visual::new(Vec2::ZERO, Vec2::X);
    for _ in 0..30 {
        visual.turn(Vec2::NEG_Y, 1.0 / 60.0);
    }
    assert_eq!(visual.sector, 6);
}

#[test]
fn the_blow_is_shown_when_the_spell_hits() {
    for spell in SpellId::ALL {
        for kind in [ActorKind::Player, ActorKind::Dragon] {
            let def = spell.def();
            let strike = strike(kind, spell);
            let blow = def.cast_time + def.steps[0].at;
            let hit = strike.frames.start + strike.windup;
            assert_eq!(strike.frame(spell, blow + 0.001), hit, "{}", def.name);
            if !def.is_instant() {
                assert_eq!(strike.frame(spell, 0.0), strike.frames.start);
                assert_eq!(strike.frame(spell, blow - 0.001), hit - 1, "{}", def.name);
            }
            // Even much later it stays inside its own animation.
            assert!(strike.frames.contains(&strike.frame(spell, 60.0)));
        }
    }
}
