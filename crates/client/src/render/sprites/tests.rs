use std::f32::consts::{FRAC_PI_4, TAU};

use bevy::prelude::*;
use drago_rules::gathering::Gathering;

use super::{
    animate::{Visual, glide_shoves, read_events, turn_between},
    attached::widths,
    clips::{Body, attack, gather, strike},
    view,
};
use crate::{
    actors::{ActorKind, Position},
    combat::{cast::CombatEvent, damage::Health, definition::Look, shove::Shove, spells::SpellId},
    items::catalog::{ItemId, Source},
    render::{Drawn, Glide, follow_updates},
    world::{
        grid::{Arena, Map},
        iso::to_screen,
        sources::Vein,
    },
};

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
fn release_matches_the_cast_even_without_steps_or_with_a_delayed_hit() {
    for spell in SpellId::ALL {
        for body in [Body::OnFoot, Body::Rider, Body::Dragon] {
            let def = spell.def();
            let strike = strike(body, spell);
            let blow = def.cast_time;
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

#[test]
fn auto_attacks_start_at_release_and_channels_keep_moving() {
    let player = Body::OnFoot;
    assert_eq!(attack(player, Look::Slash).released(0.0), 17);
    assert_eq!(attack(player, Look::Arrow).released(0.0), 31);
    assert_eq!(attack(Body::Dragon, Look::Slash).released(0.0), 18);
    for spell in [SpellId::FireTongue, SpellId::RunicDance] {
        let clip = strike(player, spell);
        assert_ne!(clip.released(0.5), clip.released(0.59));
    }
}

#[test]
fn every_piece_takes_a_whole_number_of_blows() {
    let vein = Vein {
        source: Source::Wood,
        tier: 1,
    };
    for (tool, expected) in [
        (None, 3),
        (Some(ItemId::Axe), 2),
        (Some(ItemId::Axe2), 1),
        (Some(ItemId::Axe3), 1),
        // It is for something else.
        (Some(ItemId::Pickaxe3), 3),
    ] {
        let mut gathering = Gathering::new(IVec2::ZERO, vein, tool);
        assert_eq!(gather(&gathering), (14, 0));
        let mut last = 0;
        while gathering.elapsed < gathering.time - 0.01 {
            let (frame, landed) = gather(&gathering);
            assert!((14..21).contains(&frame), "{frame}");
            assert!((last..=last + 1).contains(&landed));
            last = landed;
            gathering.elapsed += 1.0 / 60.0;
        }
        assert_eq!(last, expected, "{tool:?}");
    }
}

#[test]
fn the_cub_has_a_movement_for_each_spell() {
    let spells = ItemId::VharokCub.def().all_spells();
    let hits: Vec<_> = spells
        .map(|spell| {
            let strike = strike(Body::Rider, spell);
            strike.frames.start + strike.windup
        })
        .collect();
    assert_eq!(hits, [25, 32, 41]);
}

#[test]
fn a_shield_fits_even_at_full_health() {
    let mut health = Health::full(100.0);
    assert_eq!(widths(&health, 25.0), (20.0, 6.0));
    health.current = 40.0;
    assert_eq!(widths(&health, 25.0), (11.0, 7.0));
    assert_eq!(widths(&health, 0.0), (11.0, 0.0));
    assert_eq!(widths(&health, 0.1), (11.0, 1.0));
}

#[test]
fn short_blinks_snap_but_large_dash_and_push_updates_glide() {
    let arena = Arena {
        center: Vec2::splat(100.0),
        radius: 10.0,
        chest: Vec2::splat(100.0),
        exits: [Vec2::ZERO; 2],
    };
    let mut app = App::new();
    let mut time = Time::<()>::default();
    time.advance_by(std::time::Duration::from_millis(16));
    app.insert_resource(time)
        .insert_resource(Map::open(Vec2::splat(50.0), arena))
        .add_message::<CombatEvent>()
        .add_systems(Update, (read_events, glide_shoves, follow_updates).chain());
    let mut spawn = |distance: f32| {
        app.world_mut()
            .spawn((
                ActorKind::Player,
                Position(Vec2::X * distance),
                Glide::still(Vec2::ZERO),
                Drawn(Vec2::ZERO),
                Visual::new(Vec2::ZERO, Vec2::X),
            ))
            .id()
    };
    let blink = spawn(1.0);
    let dash = spawn(3.0);
    let push = spawn(3.0);
    app.world_mut().write_message(CombatEvent::Released {
        caster: blink,
        spell: SpellId::MirrorStep,
        rune: None,
    });
    app.world_mut()
        .entity_mut(dash)
        .insert(Shove::dash(Vec2::X, 5.0, 0.25, 1));
    app.world_mut()
        .entity_mut(push)
        .insert(Shove::forced(Vec2::X, 3.0, 0.3));
    app.update();
    let drawn = |id| app.world().get::<Drawn>(id).unwrap().0;
    assert_eq!(drawn(blink), Vec2::X);
    for id in [dash, push] {
        assert!(drawn(id).x > 0.0 && drawn(id).x < 3.0);
    }
}
