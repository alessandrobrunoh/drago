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
    config::PEACE_MANA,
    items::{
        catalog::{ItemId, Slot},
        inventory::{Item, Place},
    },
};

fn mana(game: &Game, entity: Entity) -> f32 {
    game.get::<Mana>(entity).current
}

fn leave(game: &mut Game, entity: Entity, current: f32) {
    game.set(
        entity,
        Mana {
            current,
            ..game.get::<Mana>(entity)
        },
    );
}

fn ask(game: &mut Game, spell: SpellId) {
    let aim = Aim {
        point: START + Vec2::X,
        second_point: None,
        unit: None,
    };
    game.command(PlayerCommand::Cast { spell, aim });
}

#[test]
fn a_spell_is_paid_when_it_leaves() {
    let mut game = Game::new();
    let player = game.player();
    game.hold_wooden_sword(player);
    let full = mana(&game, player);
    assert_eq!(full, ActorKind::Player.def().stats.mana);

    ask(&mut game, SpellId::Cleave);
    game.steps(3);
    assert!(game.has::<Casting>(player));
    assert_eq!(mana(&game, player), full, "not before");
    while game.has::<Casting>(player) {
        game.steps(1);
    }
    let left = full - SpellId::Cleave.def().mana;
    assert!((mana(&game, player) - left).abs() < 1.0);

    // The sword's other Q is free too.
    game.seconds(20.0);
    game.inventory(player)
        .choose_spell(Place::Equipped(Slot::Weapon), SpellId::Slash);
    ask(&mut game, SpellId::Slash);
    game.seconds(1.0);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::Slash));
    assert_eq!(mana(&game, player), full);
}

#[test]
fn without_mana_only_free_spells_start() {
    let mut game = Game::new();
    let player = game.player();
    game.hold_wooden_sword(player);
    game.set(player, InCombat::default());
    leave(&mut game, player, 5.0);
    ask(&mut game, SpellId::Cleave);
    game.steps(3);
    assert!(!game.has::<Casting>(player));
    // Not even asking the caster directly.
    game.cast(player, SpellId::Cleave, START, None);
    game.steps(3);
    assert!(!game.has::<Casting>(player));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Cleave));

    game.cast(player, SpellId::Slash, START + Vec2::X, None);
    game.steps(3);
    assert!(game.has::<Casting>(player));
}

#[test]
fn it_comes_back_faster_in_peace() {
    let mut game = Game::new();
    let player = game.player();
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X);
    assert_eq!(game.get::<Mana>(enemy), Mana::full(60.0));
    assert_eq!(PEACE_MANA, 3.5);
    for who in [player, enemy] {
        leave(&mut game, who, 0.0);
    }
    game.seconds(0.5);
    assert_eq!(mana(&game, player), 0.0);
    game.seconds(1.5);
    for (who, rate) in [(player, 3.5), (enemy, 2.0)] {
        assert_eq!(mana(&game, who), 2.0 * rate * PEACE_MANA);
        game.set(who, InCombat::default());
        leave(&mut game, who, 0.0);
    }
    game.seconds(2.0);
    assert_eq!(mana(&game, player), 7.0);
    assert_eq!(mana(&game, enemy), 4.0);
    game.seconds(30.0);
    assert_eq!(game.get::<Mana>(player), Mana::full(200.0));
    assert_eq!(game.get::<Mana>(enemy), Mana::full(60.0));
}

#[test]
fn equipment_changes_the_limit_and_the_rate_without_giving_mana() {
    let mut game = Game::new();
    let player = game.player();
    let mut inventory = game.inventory(player);
    assert!(inventory.add(Item::new(ItemId::ClothHood)));
    assert!(inventory.swap(Place::Bag(2), Place::Equipped(Slot::Helmet), None));
    game.steps(2);
    assert_eq!(game.get::<Mana>(player).max, 240.0);
    assert_eq!(mana(&game, player), 200.0);
    game.seconds(1.0);
    assert!((mana(&game, player) - 200.0 - 3.9 * PEACE_MANA).abs() < 0.001);
    assert!(
        game.inventory(player)
            .swap(Place::Bag(2), Place::Equipped(Slot::Helmet), None)
    );
    game.steps(2);
    assert_eq!(game.get::<Mana>(player), Mana::full(200.0));
}

#[test]
fn who_wakes_up_has_it_all() {
    let mut game = Game::new();
    let player = game.player();
    leave(&mut game, player, 0.0);
    game.slay(player);
    game.seconds(1.0);
    assert!(game.has::<Dead>(player));
    // At most what came back in the step of the fall.
    assert!(mana(&game, player) < 0.5, "nothing comes back to the dead");
    game.respawn(player);
    assert!(!game.has::<Dead>(player));
    assert_eq!(mana(&game, player), ActorKind::Player.def().stats.mana);
}
