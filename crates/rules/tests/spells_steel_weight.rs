//! Spells of the sword that do more than their steps say.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::ActorKind,
    combat::{
        definition::EffectKind,
        shove::Shove,
        spells::{SpellId, StatusId},
    },
};

/// Far from the player of the game, who would be one more enemy.
const FIELD: Vec2 = Vec2::new(START.x + 30.0, START.y);

#[track_caller]
fn assert_close(value: f32, expected: f32) {
    assert!((value - expected).abs() < 0.05, "{value}, not {expected}");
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
