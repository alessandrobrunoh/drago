//! What the spells of frost, light, shadow and nature do besides their steps.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::ActorKind,
    combat::{
        damage::Health,
        spells::{SpellId, StatusId},
        stats::Sheet,
    },
};

const FULL: f32 = 1000.0;

/// Someone who does not recover on its own, and takes the damage as written.
fn plain(game: &mut Game, kind: ActorKind, position: Vec2) -> Entity {
    let who = game.dummy(kind, position);
    let mut sheet = game.get::<Sheet>(who);
    sheet.0.health_regen = 0.0;
    sheet.0.damage = 1.0;
    sheet.0.healing = 1.0;
    sheet.0.physical_defence = 0.0;
    sheet.0.magic_defence = 0.0;
    game.set(who, sheet);
    game.set(who, Health::full(FULL));
    who
}

/// An adventurer and a goblin at two tiles, far from everyone else.
fn duel() -> (Game, Entity, Entity) {
    let mut game = Game::new();
    let from = START + Vec2::X * 30.0;
    let caster = plain(&mut game, ActorKind::Player, from);
    let target = plain(&mut game, ActorKind::Goblin, from + Vec2::X * 2.0);
    (game, caster, target)
}

/// Casts at the target and waits a moment after the release.
fn strike(game: &mut Game, caster: Entity, spell: SpellId, target: Entity) {
    let point = START + Vec2::X * 32.0;
    game.cast(caster, spell, point, Some(target));
    game.seconds(f64::from(spell.def().cast_time) + 0.05);
}

#[test]
fn a_snowball_hurts_more_who_is_chilled() {
    for (is_chilled, damage) in [(false, 54.0), (true, 80.0)] {
        let (mut game, caster, target) = duel();
        if is_chilled {
            game.apply(target, StatusId::Chilled.def());
        }
        strike(&mut game, caster, SpellId::Snowball, target);
        game.seconds(0.4);
        assert_eq!(game.health(target), FULL - damage);
    }
}

#[test]
fn shatter_stuns_only_who_is_chilled() {
    for is_chilled in [false, true] {
        let (mut game, caster, target) = duel();
        if is_chilled {
            game.apply(target, StatusId::Chilled.def());
        }
        strike(&mut game, caster, SpellId::Shatter, target);
        assert_eq!(game.health(target), FULL - 130.0);
        assert_eq!(game.has_status(target, StatusId::Stunned.def()), is_chilled);
        game.seconds(1.1);
        assert!(!game.has_status(target, StatusId::Stunned.def()));
    }
}

#[test]
fn the_chain_of_light_jumps_twice_and_skips_who_is_well() {
    let mut game = Game::new();
    let from = START + Vec2::X * 30.0;
    let caster = plain(&mut game, ActorKind::Goblin, from);
    // Each one is within reach only of the one before.
    let allies =
        [2.0, 6.0, 10.0, 14.0].map(|x| plain(&mut game, ActorKind::Goblin, from + Vec2::X * x));
    let healthy = plain(&mut game, ActorKind::Goblin, from + Vec2::new(3.0, 1.0));
    for ally in allies {
        game.set_health(ally, 100.0);
    }
    strike(&mut game, caster, SpellId::LightChain, allies[0]);
    assert_eq!(
        allies.map(|ally| game.health(ally)),
        [150.0, 125.0, 125.0, 100.0]
    );
    assert_eq!(game.health(healthy), FULL);
}

#[test]
fn penance_heals_the_wounded_ally_nearest_the_caster() {
    let mut game = Game::new();
    let from = START + Vec2::X * 30.0;
    let caster = plain(&mut game, ActorKind::Goblin, from);
    let target = plain(&mut game, ActorKind::Player, from + Vec2::X * 6.0);
    let near = plain(&mut game, ActorKind::Goblin, from + Vec2::Y * 2.0);
    let far = plain(&mut game, ActorKind::Goblin, from + Vec2::X * 5.0);
    for ally in [near, far] {
        game.set_health(ally, 100.0);
    }
    strike(&mut game, caster, SpellId::Penance, target);
    assert_eq!(game.health(target), FULL - 120.0);
    assert_eq!(game.health(near), 145.0);
    assert_eq!(game.health(far), 100.0);
}

#[test]
fn a_leech_gives_health_to_the_caster() {
    let (mut game, caster, target) = duel();
    game.set_health(caster, 500.0);
    strike(&mut game, caster, SpellId::Leech, target);
    assert_eq!(game.health(target), FULL - 50.0);
    assert_eq!(game.health(caster), 511.0);
}

#[test]
fn the_black_mist_silences_again_who_can_speak() {
    let (mut game, caster, target) = duel();
    let silenced = StatusId::Silenced.def();
    strike(&mut game, caster, SpellId::BlackMist, target);
    assert!(game.has_status(target, silenced));
    // Three beats have passed, but the first silence is over.
    game.seconds(2.15);
    assert_eq!(game.health(target), FULL - 45.0);
    assert!(!game.has_status(target, silenced));
    // The fourth beat silences for half of the time.
    game.seconds(0.4);
    assert!(game.has_status(target, silenced));
    game.place(target, START + Vec2::X * 45.0);
    game.seconds(1.0);
    assert!(!game.has_status(target, silenced));
}

#[test]
fn a_theft_removes_the_shield_before_it_hurts() {
    let (mut game, caster, target) = duel();
    let shield = StatusId::Warded.def();
    game.apply(target, shield);
    strike(&mut game, caster, SpellId::Theft, target);
    assert!(!game.has_status(target, shield));
    assert_eq!(game.health(target), FULL - 85.0);
    assert!(game.has_status(caster, shield));
}
