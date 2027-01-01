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
        inventory::{Inventory, Item, Place},
    },
};

/// The clothes give mana too: without them the numbers are those of the player.
fn undress(game: &mut Game, player: Entity) {
    *game.inventory(player) = Inventory::empty();
    game.steps(2);
}

/// Nothing but a staff without a rune: its Q is free and takes a chosen enemy,
/// its W is a wall. Both take a while to cast.
fn hold_staff(game: &mut Game, player: Entity) {
    let mut inventory = game.inventory(player);
    *inventory = Inventory::empty();
    assert!(inventory.put(Place::Equipped(Slot::Weapon), Item::new(ItemId::RunicRod)));
    game.steps(2);
}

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

fn ask(game: &mut Game, spell: SpellId, unit: Option<Entity>) {
    let aim = Aim {
        point: START + Vec2::X,
        second_point: None,
        unit,
    };
    game.command(PlayerCommand::Cast { spell, aim });
}

#[test]
fn a_spell_is_paid_when_it_leaves() {
    let mut game = Game::new();
    let player = game.player();
    hold_staff(&mut game, player);
    let full = mana(&game, player);
    assert_eq!(full, ActorKind::Player.def().stats.mana);

    ask(&mut game, SpellId::RunicBarrier, None);
    game.steps(3);
    assert!(game.has::<Casting>(player));
    assert_eq!(mana(&game, player), full, "not before");
    while game.has::<Casting>(player) {
        game.steps(1);
    }
    let left = full - SpellId::RunicBarrier.def().mana;
    assert!((mana(&game, player) - left).abs() < 1.0);

    // The Q is free.
    game.seconds(20.0);
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 3.0);
    ask(&mut game, SpellId::RunicOrb, Some(enemy));
    game.seconds(1.0);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::RunicOrb));
    assert_eq!(mana(&game, player), full);
}

#[test]
fn without_mana_only_free_spells_start() {
    let mut game = Game::new();
    let player = game.player();
    hold_staff(&mut game, player);
    game.set(player, InCombat::default());
    leave(&mut game, player, 5.0);
    ask(&mut game, SpellId::RunicBarrier, None);
    game.steps(3);
    assert!(!game.has::<Casting>(player));
    // Not even asking the caster directly.
    game.cast(player, SpellId::RunicBarrier, START, None);
    game.steps(3);
    assert!(!game.has::<Casting>(player));
    let cooldowns = game.get::<Cooldowns>(player);
    assert!(cooldowns.is_ready(SpellId::RunicBarrier));

    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 3.0);
    ask(&mut game, SpellId::RunicOrb, Some(enemy));
    game.steps(3);
    assert!(game.has::<Casting>(player));
}

#[test]
fn it_comes_back_faster_in_peace() {
    let mut game = Game::new();
    let player = game.player();
    undress(&mut game, player);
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
    undress(&mut game, player);
    let head = Place::Equipped(Slot::Helmet);
    assert!(
        game.inventory(player)
            .put(head, Item::new(ItemId::PlateHelmet))
    );
    game.steps(2);
    assert_eq!(game.get::<Mana>(player).max, 230.0);
    assert_eq!(mana(&game, player), 200.0);
    game.seconds(1.0);
    assert!((mana(&game, player) - 200.0 - 3.9 * PEACE_MANA).abs() < 0.001);
    assert!(game.inventory(player).swap(head, Place::Bag(0), None));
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
