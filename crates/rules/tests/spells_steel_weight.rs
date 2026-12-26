//! Spells of swords, axes, maces and spears that do more than their steps say,
//! and the statuses that only they give.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::ActorKind,
    combat::{
        definition::{EffectKind, School},
        shove::Shove,
        spells::{SpellId, StatusId},
        status::Statuses,
    },
};

/// Far from the player of the game, who would be one more enemy.
const FIELD: Vec2 = Vec2::new(START.x + 30.0, START.y);

/// What the defence of a goblin leaves of a physical blow.
const GOBLIN: f32 = 1.0 / 1.3;

#[track_caller]
fn assert_close(value: f32, expected: f32) {
    assert!((value - expected).abs() < 0.05, "{value}, not {expected}");
}

#[test]
fn bark_grows_with_the_enemies_around_up_to_a_limit() {
    for (near, shield) in [(0, 45.0), (1, 70.0), (3, 120.0), (4, 145.0), (6, 145.0)] {
        let mut game = Game::new();
        let caster = game.dummy(ActorKind::Player, FIELD);
        for index in 0..near {
            let way = Vec2::from_angle(index as f32);
            game.dummy(ActorKind::Goblin, FIELD + way * 2.0);
        }
        game.dummy(ActorKind::Goblin, FIELD + Vec2::X * 5.0);
        game.cast(caster, SpellId::Bark, FIELD, None);
        game.steps(3);
        assert_close(game.get::<Statuses>(caster).shield(), shield);
    }
}

#[test]
fn rebound_jumps_to_the_two_nearest_enemies_with_half_the_damage() {
    let mut game = Game::new();
    let caster = game.dummy(ActorKind::Player, FIELD);
    let mut goblin = |x: f32| game.dummy(ActorKind::Goblin, FIELD + Vec2::X * x);
    let [target, first, second, third, far] = [2.0, 3.0, 4.0, 5.0, 9.0].map(&mut goblin);
    let full = game.health(target);
    game.cast(caster, SpellId::Rebound, FIELD, Some(target));
    game.seconds(0.6);
    assert_close(full - game.health(target), 115.0 * GOBLIN);
    assert_close(full - game.health(first), 57.5 * GOBLIN);
    assert_close(full - game.health(second), 57.5 * GOBLIN);
    assert_eq!(game.health(third), full);
    assert_eq!(game.health(far), full);
}

#[test]
fn a_javelin_hurts_more_from_far_away() {
    for tiles in [2.0, 5.0, 9.0] {
        let mut game = Game::new();
        let caster = game.dummy(ActorKind::Player, FIELD);
        let target = game.dummy(ActorKind::Goblin, FIELD + Vec2::X * tiles);
        let full = game.health(target);
        game.cast(caster, SpellId::Javelin, FIELD + Vec2::X, None);
        game.seconds(1.2);
        let expected = (95.0 + 9.5 * tiles) * GOBLIN;
        assert_close(full - game.health(target), expected);
    }
}

#[test]
fn the_crossed_guard_gives_back_half_and_does_not_move() {
    let mut game = Game::new();
    let guard = game.dummy(ActorKind::Player, FIELD);
    let enemy = game.dummy(ActorKind::Goblin, FIELD + Vec2::X * 2.0);
    game.cast(guard, SpellId::CrossedGuard, FIELD, None);
    game.steps(3);
    assert!(game.has_status(guard, StatusId::Parrying.def()));

    let (own, other) = (game.health(guard), game.health(enemy));
    game.hit(enemy, SpellId::Slash, &[guard], 100.0);
    let lost = own - game.health(guard);
    assert!(lost > 0.0);
    assert_close(other - game.health(enemy), lost / 2.0);
    game.affect(enemy, guard, EffectKind::Push(2.0));
    assert!(!game.has::<Shove>(guard));

    game.seconds(2.6);
    assert!(!game.has_status(guard, StatusId::Parrying.def()));
    game.affect(enemy, guard, EffectKind::Push(2.0));
    assert!(game.has::<Shove>(guard));
}

#[test]
fn the_fever_makes_every_blow_stronger_on_both_sides() {
    let mut game = Game::new();
    let caster = game.dummy(ActorKind::Player, FIELD);
    let enemy = game.dummy(ActorKind::Goblin, FIELD + Vec2::X * 2.0);
    let blow = |game: &mut Game, author, target| {
        let before = game.health(target);
        game.hit(author, SpellId::Slash, &[target], 50.0);
        before - game.health(target)
    };
    let dealt = blow(&mut game, caster, enemy);
    let taken = blow(&mut game, enemy, caster);
    game.cast(caster, SpellId::WoodFever, FIELD, None);
    game.steps(3);
    assert!(game.has_status(caster, StatusId::Feverish.def()));
    let stronger = blow(&mut game, caster, enemy);
    assert_close(stronger, dealt * 1.3);
    let weaker = blow(&mut game, enemy, caster);
    assert_close(weaker, taken * 1.15);
    game.seconds(6.1);
    assert!(!game.has_status(caster, StatusId::Feverish.def()));
}

#[test]
fn the_iron_voice_hardens_the_allies_who_hear_it() {
    let mut game = Game::new();
    // Goblins are always on the same side.
    let caster = game.dummy(ActorKind::Goblin, FIELD);
    let near = game.dummy(ActorKind::Goblin, FIELD + Vec2::X * 4.0);
    let far = game.dummy(ActorKind::Goblin, FIELD + Vec2::X * 8.0);
    let enemy = game.dummy(ActorKind::Player, FIELD + Vec2::Y * 2.0);
    game.cast(caster, SpellId::IronVoice, FIELD, None);
    game.steps(3);
    for who in [caster, near] {
        let statuses = game.get::<Statuses>(who);
        for school in [School::Physical, School::Magic] {
            assert_close(statuses.defence_multiplier(school), 1.3);
        }
    }
    for who in [far, enemy] {
        assert!(!game.has_status(who, StatusId::Ironclad.def()));
    }
    game.seconds(5.1);
    assert!(!game.has_status(near, StatusId::Ironclad.def()));
}
