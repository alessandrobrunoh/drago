//! What spells cost, and how it comes back.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, player::PlayerCommand},
    combat::{
        cast::{Aim, Casting, Cooldowns},
        damage::Dead,
        fight::InCombat,
        mana::Mana,
        spells::SpellId,
    },
    config::{MANA_IN_COMBAT, MANA_IN_PEACE, PLAYER_RESPAWN},
};

fn mana(game: &Game, entity: Entity) -> f32 {
    game.get::<Mana>(entity).current
}

fn leave(game: &mut Game, entity: Entity, current: f32) {
    game.set(
        entity,
        Mana {
            current,
            ..default()
        },
    );
}

fn ask(game: &mut Game, spell: SpellId) {
    let aim = Aim {
        point: START + Vec2::X,
        unit: None,
    };
    game.command(PlayerCommand::Cast { spell, aim });
}

#[test]
fn a_spell_is_paid_when_it_leaves() {
    let mut game = Game::new();
    let player = game.player();
    let full = mana(&game, player);
    assert_eq!(full, ActorKind::Player.def().mana);

    ask(&mut game, SpellId::Whirlwind);
    game.steps(3);
    assert!(game.has::<Casting>(player));
    assert_eq!(mana(&game, player), full, "not before");
    while game.has::<Casting>(player) {
        game.steps(1);
    }
    let left = full - SpellId::Whirlwind.def().mana;
    assert!((mana(&game, player) - left).abs() < 1.0);

    // The first spell of a weapon is always free.
    game.seconds(20.0);
    ask(&mut game, SpellId::Slash);
    game.seconds(1.0);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
    assert_eq!(mana(&game, player), full);
}

#[test]
fn without_mana_only_free_spells_start() {
    let mut game = Game::new();
    let player = game.player();
    game.set(player, InCombat::default());
    leave(&mut game, player, 5.0);
    ask(&mut game, SpellId::Whirlwind);
    game.steps(3);
    assert!(!game.has::<Casting>(player));
    // Not even asking the caster directly.
    game.cast(player, SpellId::Whirlwind, START, None);
    game.steps(3);
    assert!(!game.has::<Casting>(player));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Whirlwind));

    ask(&mut game, SpellId::Slash);
    game.steps(3);
    assert!(game.has::<Casting>(player));
}

#[test]
fn it_comes_back_faster_in_peace() {
    let mut game = Game::new();
    let player = game.player();
    leave(&mut game, player, 0.0);
    game.seconds(2.0);
    assert!((mana(&game, player) - 2.0 * MANA_IN_PEACE).abs() < 0.5);
    game.seconds(60.0);
    let full = ActorKind::Player.def().mana;
    assert_eq!(mana(&game, player), full, "and never more than the most");

    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X);
    game.cast(enemy, SpellId::Slash, START, None);
    game.seconds(1.0);
    assert!(game.has::<InCombat>(player));
    leave(&mut game, player, 0.0);
    game.seconds(2.0);
    assert!((mana(&game, player) - 2.0 * MANA_IN_COMBAT).abs() < 0.5);
}

#[test]
fn enemies_cast_for_free() {
    let mut game = Game::new();
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 40.0);
    assert!(!game.has::<Mana>(enemy));
    game.cast(enemy, SpellId::Whirlwind, START, None);
    game.steps(3);
    assert!(game.has::<Casting>(enemy));
}

#[test]
fn who_wakes_up_has_it_all() {
    let mut game = Game::new();
    let player = game.player();
    leave(&mut game, player, 0.0);
    game.set_health(player, 0.0);
    game.seconds(1.0);
    assert!(game.has::<Dead>(player));
    // At most what came back in the step of the fall.
    assert!(mana(&game, player) < 0.5, "nothing comes back to the dead");
    game.seconds(f64::from(PLAYER_RESPAWN));
    assert!(!game.has::<Dead>(player));
    assert_eq!(mana(&game, player), ActorKind::Player.def().mana);
}
