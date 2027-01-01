//! Burns and blinks: what goes beyond the steps of a spell.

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
fn burning_adds_up_to_three_times_and_then_stops() {
    let mut game = Game::new();
    let caster = caster(&mut game);
    let enemy = enemy(&mut game, 1.0);
    let burning = StatusId::Burning.def();
    for (cast, expected) in [1, 2, 3, 3].into_iter().enumerate() {
        game.give(enemy, caster, Dose::new(burning), cast as u32 + 1);
        game.seconds(1.5);
        assert_eq!(game.get::<Statuses>(enemy).level_of(burning), expected);
    }
    game.seconds(4.0);
    assert!(!game.has_status(enemy, burning));
}

#[test]
fn only_the_magic_defence_slows_down_the_burning() {
    let mut game = Game::new();
    let caster = caster(&mut game);
    let enemies = [1.0, 2.0, 3.0].map(|distance| enemy(&mut game, distance));
    let [bare, magic, physical] = enemies;
    let mut sheet = game.get::<Sheet>(magic);
    sheet.0.magic_defence = 100.0;
    game.set(magic, sheet);
    let mut sheet = game.get::<Sheet>(physical);
    sheet.0.physical_defence = 100.0;
    game.set(physical, sheet);
    for who in enemies {
        burn(&mut game, who, caster, 3);
    }
    game.seconds(4.2);
    let lost = |who| FULL - game.health(who);
    assert!(lost(bare) > 0.0);
    assert!((lost(magic) - lost(bare) / 2.0).abs() < 0.01);
    assert_eq!(lost(physical), lost(bare));
}

#[test]
fn a_blink_strikes_where_it_arrives() {
    let spell = SpellId::MirrorStep;
    let mut game = Game::new();
    let caster = caster(&mut game);
    let left_behind = enemy(&mut game, 1.0);
    let reached = enemy(&mut game, 5.5);
    game.cast(caster, spell, FROM + Vec2::X, None);
    game.seconds(f64::from(spell.def().cast_time) + 0.1);
    let moved = game.get::<Position>(caster).0.x - FROM.x;
    assert!((moved - 5.0).abs() < 0.001, "{moved}");
    // The mirror breaks a moment later.
    for who in [left_behind, reached] {
        assert_eq!(game.health(who), FULL);
    }
    game.seconds(f64::from(spell.def().duration()));
    assert_eq!(game.health(left_behind), FULL);
    assert_eq!(game.health(reached), FULL - 110.0);
}
