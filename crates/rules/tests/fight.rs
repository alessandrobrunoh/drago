//! The state of who is fighting, and the health that comes back in peace.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{ActorKind, enemies::Minion, player::PlayerCommand},
    combat::{
        damage::{Dead, Health, Shielded},
        definition::{Dose, EffectKind},
        fight::InCombat,
        spells::{SpellId, StatusId},
    },
    config::COMBAT_TIME,
    items::{
        catalog::{ItemId, Slot},
        chest::Chest,
        inventory::{Inventory, Place},
    },
    world::grid::{Camp, Map},
};

const HAND: Place = Place::Equipped(Slot::Weapon);

#[test]
fn a_blow_puts_both_players_in_combat() {
    let mut game = Game::new();
    let host = game.player();
    let near = game.guest(7, START + Vec2::X);
    let far = game.guest(8, START + Vec2::X * 9.0);
    game.steps(2);
    assert!(!game.has::<InCombat>(host));
    game.hit(host, SpellId::Slash, &[near], 37.0);
    game.seconds(1.0);
    assert!(game.has::<InCombat>(host) && game.has::<InCombat>(near));
    assert!(!game.has::<InCombat>(far));

    game.seconds(f64::from(COMBAT_TIME) - 1.5);
    assert!(game.has::<InCombat>(host));
    game.seconds(1.5);
    assert!(!game.has::<InCombat>(host) && !game.has::<InCombat>(near));
}

#[test]
fn every_blow_starts_the_wait_again() {
    let mut game = Game::new();
    let host = game.player();
    game.guest(7, START + Vec2::X);
    game.steps(2);
    let left = |game: &Game| game.get::<InCombat>(host).remaining();
    game.cast(host, SpellId::Slash, START + Vec2::X, None);
    game.seconds(6.0);
    assert!(left(&game) < COMBAT_TIME - 5.0, "{}", left(&game));
    game.cast(host, SpellId::Slash, START + Vec2::X, None);
    game.seconds(1.0);
    assert!(left(&game) > COMBAT_TIME - 1.0, "{}", left(&game));
}

#[test]
fn enemies_put_a_player_in_combat_too() {
    let mut game = Game::new();
    let host = game.player();
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X);
    game.hit(goblin, SpellId::Slash, &[host], 37.0);
    game.seconds(1.0);
    assert!(game.has::<InCombat>(host));
    assert!(game.has::<InCombat>(goblin));

    let other = game.guest(7, START + Vec2::Y * 9.0);
    let archer = game.dummy(ActorKind::Archer, START + Vec2::new(1.0, 9.0));
    game.steps(2);
    game.hit(other, SpellId::Slash, &[archer], 37.0);
    game.seconds(1.0);
    assert!(game.get::<Health>(archer).fraction() < 1.0);
    assert!(game.has::<InCombat>(other));
    assert!(game.has::<InCombat>(archer));
}

#[test]
fn each_tick_keeps_both_sides_fighting() {
    let mut game = Game::new();
    let player = game.player();
    let target = game.dummy(ActorKind::Goblin, START + Vec2::X);
    game.give(target, player, Dose::new(StatusId::Burning.def()), 1);
    game.seconds(f64::from(COMBAT_TIME) + 2.0);
    for who in [player, target] {
        assert!(game.has::<InCombat>(who));
    }
    game.seconds(2.1);
    for who in [player, target] {
        assert!(!game.has::<InCombat>(who));
    }
}

#[test]
fn spells_that_hurt_nobody_are_not_a_fight() {
    let mut game = Game::new();
    let host = game.player();
    game.set_health(host, 500.0);
    game.affect(host, host, EffectKind::Heal(32.0));
    game.seconds(1.0);
    game.hit(host, SpellId::Slash, &[], 37.0);
    game.seconds(1.0);
    assert!(!game.has::<InCombat>(host), "nobody was there");

    let dummy = game.dummy(ActorKind::Goblin, START + Vec2::X);
    game.set(dummy, Shielded);
    game.hit(host, SpellId::Slash, &[dummy], 37.0);
    game.seconds(1.0);
    assert!(!game.has::<InCombat>(host), "the target was protected");
}

#[test]
fn spells_and_equipment_cannot_change_in_combat() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    game.steps(2);
    game.hit(guest, SpellId::Slash, &[host], 37.0);
    game.seconds(1.0);
    assert!(game.has::<InCombat>(host));

    let helmet = Place::Equipped(Slot::Helmet);
    let choose = PlayerCommand::ChooseSpell {
        place: helmet,
        spell: SpellId::Concentration,
    };
    let wear = PlayerCommand::MoveItem {
        from: Place::Bag(0),
        to: HAND,
    };
    let undress = PlayerCommand::MoveItem {
        from: HAND,
        to: Place::Bag(9),
    };
    let tidy = PlayerCommand::MoveItem {
        from: Place::Bag(1),
        to: Place::Bag(5),
    };
    let chest = Chest::default();
    for command in [choose, wear, undress, tidy] {
        game.command(command);
    }
    game.steps(3);
    assert_eq!(game.weapon(host), Some(ItemId::RunicSabre));
    let choice = |game: &mut Game| {
        let helmet = game.inventory(host).get(helmet, &chest).unwrap();
        helmet.spell(0)
    };
    assert_eq!(choice(&mut game), Some(SpellId::VitalShield));
    // The bag can always be put in order.
    assert!(game.inventory(host).get(Place::Bag(5), &chest).is_some());

    game.seconds(f64::from(COMBAT_TIME));
    for command in [choose, wear] {
        game.command(command);
    }
    game.steps(3);
    assert_eq!(game.weapon(host), Some(ItemId::RunicLongbow));
    assert_eq!(choice(&mut game), Some(SpellId::Concentration));
}

#[test]
fn health_comes_back_only_in_peace() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    game.steps(2);
    let max = game.get::<Health>(host).max;
    game.hit(guest, SpellId::Slash, &[host], 37.0);
    game.seconds(1.0);
    game.set_health(host, max / 2.0);
    game.seconds(5.0);
    assert_eq!(game.health(host), max / 2.0);

    game.seconds(5.0);
    assert!(!game.has::<InCombat>(host));
    let before = game.health(host);
    game.seconds(5.0);
    let gained = (game.health(host) - before) / max;
    assert!((gained - 0.15).abs() < 0.001, "{gained}");

    // Never beyond the maximum.
    game.set_health(host, max - 1.0);
    game.seconds(2.0);
    assert_eq!(game.health(host), max);
}

/// Who lost everything can start again: no armor, and only its blows.
#[test]
fn a_wooden_sword_is_enough_for_a_goblin() {
    let camp = START + Vec2::X * 8.0;
    let mut map = Map::open(START, ARENA);
    map.camps.push(Camp {
        position: camp,
        members: vec![ActorKind::Goblin],
    });
    let mut game = Game::on(map);
    let player = game.player();
    let mut inventory = Inventory::empty();
    assert!(inventory.arm());
    *game.inventory(player) = inventory;
    game.steps(3);
    let world = game.app.world_mut();
    let goblin = world
        .query_filtered::<Entity, With<Minion>>()
        .single(world)
        .expect("one goblin");
    let is_standing =
        |game: &Game| game.app.world().get_entity(goblin).is_ok() && !game.has::<Dead>(goblin);
    for _ in 0..60 {
        if !is_standing(&game) {
            break;
        }
        game.command(PlayerCommand::Attack(goblin));
        game.seconds(1.0);
        assert!(!game.has::<Dead>(player));
    }
    assert!(!is_standing(&game));
    assert_eq!(game.weapon(player), Some(ItemId::WoodenSword));
}

#[test]
fn death_ends_the_fight() {
    let mut game = Game::new();
    let host = game.player();
    let guest = game.guest(7, START + Vec2::X);
    game.steps(2);
    game.set_health(host, 1.0);
    game.hit(guest, SpellId::Slash, &[host], 37.0);
    game.seconds(1.0);
    assert!(game.has::<Dead>(host));
    assert!(!game.has::<InCombat>(host));
    assert_eq!(game.health(host), 0.0, "the dead do not recover");
}

/// Where the camp of [`camp`] is: within sight of the start.
const CAMP: Vec2 = Vec2::new(START.x + 6.0, START.y);

/// Small enemies that have noticed the player.
fn camp(members: usize) -> (Game, Entity, Vec<Entity>) {
    let mut map = Map::open(START, ARENA);
    map.camps.push(Camp {
        position: CAMP,
        members: vec![ActorKind::Goblin; members],
    });
    let mut game = Game::on(map);
    let player = game.player();
    let world = game.app.world_mut();
    let goblins: Vec<Entity> = world
        .query_filtered::<Entity, With<Minion>>()
        .iter(world)
        .collect();
    for &goblin in &goblins {
        game.set(goblin, Health::full(1e5));
    }
    (game, player, goblins)
}

/// The player strikes an enemy that has no health left to spare.
fn finish_off(game: &mut Game, player: Entity, enemy: Entity) {
    game.set_health(enemy, 1.0);
    game.hit(player, SpellId::Slash, &[enemy], 40.0);
    game.steps(2);
    assert!(game.has::<Dead>(enemy));
}

#[test]
fn the_death_of_the_last_enemy_ends_the_fight_at_once() {
    let (mut game, player, goblins) = camp(1);
    game.hit(player, SpellId::Slash, &[goblins[0]], 20.0);
    game.steps(2);
    assert!(game.has::<InCombat>(player));
    finish_off(&mut game, player, goblins[0]);
    assert!(!game.has::<InCombat>(player));
}

#[test]
fn an_enemy_that_is_still_coming_keeps_the_fight() {
    let (mut game, player, goblins) = camp(2);
    finish_off(&mut game, player, goblins[0]);
    assert!(game.has::<InCombat>(player));
    finish_off(&mut game, player, goblins[1]);
    assert!(!game.has::<InCombat>(player));
}

#[test]
fn an_enemy_that_gives_up_ends_the_fight() {
    let (mut game, player, goblins) = camp(1);
    game.hit(player, SpellId::Slash, &[goblins[0]], 20.0);
    game.steps(2);
    assert!(game.has::<InCombat>(player));
    game.place(player, START - Vec2::X * 30.0);
    game.seconds(2.0);
    assert!(!game.has::<InCombat>(player));
}

#[test]
fn a_fight_with_a_player_lasts_after_the_enemies_are_dead() {
    let (mut game, player, goblins) = camp(1);
    let guest = game.guest(7, START - Vec2::X);
    game.steps(2);
    game.hit(guest, SpellId::Slash, &[player], 10.0);
    finish_off(&mut game, player, goblins[0]);
    game.seconds(f64::from(COMBAT_TIME) - 1.0);
    assert!(game.has::<InCombat>(player));
    game.seconds(1.5);
    assert!(!game.has::<InCombat>(player));
}

/// Bosses, like whoever has no list of its own, only let go when they are gone.
#[test]
fn an_enemy_without_a_list_keeps_the_fight_while_it_lives() {
    let mut game = Game::new();
    let player = game.player();
    let boss = game.dummy(ActorKind::Goblin, START + Vec2::X * 3.0);
    game.hit(boss, SpellId::Slash, &[player], 20.0);
    game.seconds(3.0);
    assert!(game.has::<InCombat>(player));
    game.app.world_mut().despawn(boss);
    game.steps(2);
    assert!(!game.has::<InCombat>(player));
}

#[test]
fn what_a_dead_enemy_left_working_starts_no_fight() {
    let mut game = Game::new();
    let player = game.player();
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X * 3.0);
    game.give(player, goblin, Dose::new(StatusId::Burning.def()), 1);
    game.set(goblin, Dead);
    for _ in 0..8 {
        game.seconds(0.4);
        assert!(!game.has::<InCombat>(player));
    }
}

/// The player and the only enemy of the camp so far apart that it does not come
/// after them: it is going home.
fn apart() -> (Game, Entity, Entity) {
    let (mut game, player, goblins) = camp(1);
    game.place(player, START - Vec2::X * 20.0);
    game.place(goblins[0], CAMP + Vec2::Y * 6.0);
    game.steps(2);
    assert!(!game.has::<InCombat>(player));
    (game, player, goblins[0])
}

#[test]
fn blows_on_an_enemy_going_home_keep_the_fight_without_a_break() {
    let (mut game, player, goblin) = apart();
    for _ in 0..4 {
        game.hit(player, SpellId::Slash, &[goblin], 20.0);
        for _ in 0..10 {
            game.seconds(0.1);
            assert!(game.has::<InCombat>(player));
        }
    }
    // A second has passed since the last blow.
    game.seconds(0.7);
    assert!(game.has::<InCombat>(player));
    game.seconds(0.5);
    assert!(!game.has::<InCombat>(player));
}

#[test]
fn a_blow_taken_by_a_shield_keeps_the_fight_for_a_moment() {
    let (mut game, player, goblin) = apart();
    // Both before the enemy thinks again: at home it sheds what it has on.
    game.apply(goblin, StatusId::Warded.def());
    game.hit(player, SpellId::Slash, &[goblin], 20.0);
    game.seconds(1.5);
    assert!(game.has::<InCombat>(player));
    game.seconds(1.0);
    assert!(!game.has::<InCombat>(player));
}
