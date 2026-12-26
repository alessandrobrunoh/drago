//! Spells of daggers, bows, crossbows and fire that do more than their steps say.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position},
    combat::{
        damage::Health,
        definition::Dose,
        spells::{SpellId, StatusId},
        stats::Sheet,
        status::Statuses,
    },
};

/// Far from the player, who would be hit too.
const FROM: Vec2 = Vec2::new(START.x + 30.0, START.y);

const FULL: f32 = 1000.0;

fn caster(game: &mut Game) -> Entity {
    game.dummy(ActorKind::Player, FROM)
}

/// An enemy without defences, some tiles to the right of the caster.
fn enemy(game: &mut Game, distance: f32) -> Entity {
    let enemy = game.dummy(ActorKind::Goblin, FROM + Vec2::X * distance);
    let mut sheet = game.get::<Sheet>(enemy);
    sheet.0.physical_defence = 0.0;
    sheet.0.magic_defence = 0.0;
    game.set(enemy, sheet);
    game.set(enemy, Health::full(FULL));
    enemy
}

/// Its first tick comes after a second.
fn burn(game: &mut Game, enemy: Entity, author: Entity, times: u32) {
    let burn = Dose::new(StatusId::Burning.def());
    for cast in 0..times {
        game.give(enemy, author, burn, 1000 + cast);
    }
}

#[test]
fn a_spark_hurts_more_who_is_already_burning() {
    for (burns, damage) in [(0, 52.0), (1, 82.0), (3, 82.0)] {
        let mut game = Game::new();
        let caster = caster(&mut game);
        let enemy = enemy(&mut game, 3.0);
        burn(&mut game, enemy, caster, burns);
        game.cast(caster, SpellId::Spark, FROM, Some(enemy));
        game.seconds(0.4);
        assert_eq!(game.health(enemy), FULL - damage, "{burns}");
    }
}

#[test]
fn a_flare_up_bursts_once_for_each_burn() {
    let mut game = Game::new();
    let caster = caster(&mut game);
    let cold = enemy(&mut game, 2.0);
    let warm = enemy(&mut game, 4.0);
    let hot = enemy(&mut game, 6.0);
    let far = enemy(&mut game, 9.0);
    burn(&mut game, warm, caster, 1);
    burn(&mut game, hot, caster, 3);
    burn(&mut game, far, caster, 3);
    game.cast(caster, SpellId::FlareUp, FROM, None);
    game.seconds(0.5);
    assert_eq!(game.health(cold), FULL - 10.0);
    assert_eq!(game.health(warm), FULL - 10.0 - 60.0);
    assert_eq!(game.health(hot), FULL - 10.0 - 180.0);
    assert_eq!(game.health(far), FULL);
}

#[test]
fn bleeding_adds_up_to_three_times_and_then_stops() {
    let mut game = Game::new();
    let caster = caster(&mut game);
    let enemy = enemy(&mut game, 1.0);
    let bleeding = StatusId::Bleeding.def();
    for expected in [1, 2, 3, 3] {
        game.cast(caster, SpellId::Drip, FROM, Some(enemy));
        game.seconds(1.5);
        assert_eq!(game.get::<Statuses>(enemy).level_of(bleeding), expected);
    }
    game.seconds(4.0);
    assert!(!game.has_status(enemy, bleeding));
}

#[test]
fn only_the_physical_defence_slows_down_the_bleeding() {
    let mut game = Game::new();
    let caster = caster(&mut game);
    let enemy = enemy(&mut game, 1.0);
    let mut sheet = game.get::<Sheet>(enemy);
    sheet.0.physical_defence = 100.0;
    game.set(enemy, sheet);
    let bleeding = Dose::new(StatusId::Bleeding.def());
    for cast in 1..=3 {
        game.give(enemy, caster, bleeding, cast);
    }
    game.seconds(4.2);
    // Four ticks of three levels, halved.
    let lost = FULL - game.health(enemy);
    assert!((lost - 30.0).abs() < 0.01, "{lost}");
}

#[test]
fn a_pavise_covers_only_who_is_behind_it() {
    let mut game = Game::new();
    let guarded = StatusId::Guarded.def();
    let caster = game.dummy(ActorKind::Goblin, FROM);
    let beside = game.dummy(ActorKind::Goblin, FROM + Vec2::new(1.0, 1.5));
    let ahead = game.dummy(ActorKind::Goblin, FROM + Vec2::X * 3.5);
    game.cast(caster, SpellId::Pavise, FROM + Vec2::X, None);
    game.seconds(0.4);
    assert!(game.has_status(caster, guarded));
    assert!(game.has_status(beside, guarded));
    assert!(!game.has_status(ahead, guarded));
    // It stays where it was planted, and not for ever.
    game.place(beside, FROM - Vec2::X * 4.0);
    game.seconds(1.5);
    assert!(game.has_status(caster, guarded));
    assert!(!game.has_status(beside, guarded));
    game.seconds(3.0);
    assert!(!game.has_status(caster, guarded));
}

#[test]
fn a_blink_strikes_where_it_arrives() {
    for (spell, distance, damage) in [
        (SpellId::Emerge, 4.0, 130.0),
        // With the first hit of the burn.
        (SpellId::FireLeap, 4.5, 95.0 + 5.0),
    ] {
        let mut game = Game::new();
        let caster = caster(&mut game);
        let left_behind = enemy(&mut game, 1.0);
        let reached = enemy(&mut game, 5.5);
        game.cast(caster, spell, FROM + Vec2::X, None);
        game.seconds(0.2);
        let moved = game.get::<Position>(caster).0.x - FROM.x;
        assert!((moved - distance).abs() < 0.001, "{spell:?}: {moved}");
        assert_eq!(game.health(left_behind), FULL, "{spell:?}");
        assert_eq!(game.health(reached), FULL - damage, "{spell:?}");
    }
}

#[test]
fn the_hunter_is_fast_only_after_the_dash() {
    let mut game = Game::new();
    let hasted = StatusId::Hasted.def();
    let caster = caster(&mut game);
    game.cast(caster, SpellId::HunterStep, FROM + Vec2::X, None);
    game.seconds(0.1);
    assert!(!game.has_status(caster, hasted));
    game.seconds(0.3);
    assert!(game.has_status(caster, hasted));
    let moved = game.get::<Position>(caster).0.x - FROM.x;
    assert!((moved - 3.5).abs() < 0.001, "{moved}");
    game.seconds(2.0);
    assert!(!game.has_status(caster, hasted));
}
