//! Weapon attacks and the orders that keep them going.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{
        ActorKind, Mover, Position,
        player::{Order, PlayerCommand},
    },
    battle::Team,
    combat::{
        attack::{Arms, AutoAttack},
        cast::{Aim, Casting},
        damage::Shielded,
        mana::Mana,
        spells::{SpellId, StatusId},
    },
    items::{
        catalog::{ItemId, Slot},
        inventory::Place,
    },
    world::grid::Map,
};

#[test]
fn haste_doubles_the_rate_without_spending_mana() {
    for (haste, hits) in [(false, 2.0), (true, 4.0)] {
        let mut game = Game::new();
        let player = game.player();
        let foe = game.dummy(ActorKind::Goblin, START + Vec2::X);
        if haste {
            game.apply(player, StatusId::Nimble.def());
        }
        let full = game.health(foe);
        game.command(PlayerCommand::Attack(foe));
        game.steps(3);
        let blow = full - game.health(foe);
        assert!(blow > 0.0);
        game.seconds(1.6);
        assert!((full - game.health(foe) - hits * blow).abs() < 0.01);
        assert_eq!(game.get::<Mana>(player).fraction(), 1.0);
    }
}

#[test]
fn only_a_stationary_attacker_hits_but_the_clock_keeps_running() {
    let mut game = Game::new();
    let foe = game.player();
    let source = game.dummy(ActorKind::Archer, START + Vec2::X);
    let mut auto = game.get::<AutoAttack>(source);
    auto.target = Some(foe);
    game.set(source, auto);
    game.steps(1);
    let after = game.health(foe);
    let mut mover = Mover::default();
    mover.go_to(
        game.resource::<Map>(),
        START + Vec2::X,
        START + Vec2::X * 8.0,
    );
    game.set(source, mover);
    game.seconds(1.4);
    assert_eq!(game.health(foe), after);
    game.set(source, Mover::default());
    game.steps(1);
    assert!(game.health(foe) < after);
}

#[test]
fn each_weapon_reaches_the_edge_of_the_body() {
    for (weapon, range) in [
        (ItemId::Sword, 2.0),
        (ItemId::Bow, 8.0),
        (ItemId::FireStaff, 7.0),
        (ItemId::HolyStaff, 7.0),
        (ItemId::Mace, 2.0),
        (ItemId::DragonSpear, 3.0),
        (ItemId::WarBell, 2.0),
        (ItemId::Anvil, 2.0),
        (ItemId::BannerSpear, 3.0),
        (ItemId::Harpoon, 3.0),
        (ItemId::FrostStaff, 7.0),
        (ItemId::Icicle, 7.0),
        (ItemId::WinterMirror, 7.0),
        (ItemId::DawnChime, 7.0),
        (ItemId::Reliquary, 7.0),
        (ItemId::Crossbow, 8.0),
        (ItemId::Nailer, 8.0),
        (ItemId::Bellows, 8.0),
        (ItemId::Brazier, 7.0),
        (ItemId::LavaLantern, 7.0),
        (ItemId::Fangs, 2.0),
        (ItemId::Thorn, 2.0),
        (ItemId::Shears, 2.0),
        (ItemId::BoneBow, 8.0),
        (ItemId::HuntingHarp, 8.0),
        (ItemId::CrescentBlade, 2.0),
        (ItemId::LavaBlade, 2.0),
        (ItemId::LogAxe, 2.0),
        (ItemId::WheelAxe, 2.0),
        (ItemId::StagAxe, 2.0),
        (ItemId::ShadowStaff, 7.0),
        (ItemId::AshBook, 7.0),
        (ItemId::RavenPerch, 7.0),
        (ItemId::RootStaff, 7.0),
        (ItemId::Hive, 7.0),
        (ItemId::MushroomStaff, 7.0),
    ] {
        let mut game = Game::new();
        let source = game.dummy(ActorKind::Player, START);
        game.set(source, Arms(weapon.def().attack));
        let edge = START + Vec2::X * (range + ActorKind::Goblin.def().radius);
        let foe = game.dummy(ActorKind::Goblin, edge + Vec2::X * 0.01);
        let mut auto = game.get::<AutoAttack>(source);
        auto.target = Some(foe);
        game.set(source, auto);
        let full = game.health(foe);
        game.steps(1);
        assert_eq!(game.health(foe), full, "{weapon:?}");
        game.place(foe, edge - Vec2::X * 0.01);
        game.steps(1);
        assert!(game.health(foe) < full, "{weapon:?}");
    }
}

#[test]
fn chase_stops_in_range_and_new_orders_or_death_end_it() {
    let mut game = Game::new();
    let player = game.player();
    let at = START + Vec2::X * 6.0;
    let foe = game.dummy(ActorKind::Goblin, at);
    let full = game.health(foe);
    game.command(PlayerCommand::Attack(foe));
    game.seconds(1.3);
    assert!(game.health(foe) < full);
    assert!(!game.get::<Mover>(player).is_moving());
    assert!((2.2..=2.35).contains(&game.get::<Position>(player).0.distance(at)));
    for command in [PlayerCommand::Stop, PlayerCommand::MoveTo(START)] {
        game.command(command);
        game.steps(3);
        assert_eq!(game.get::<AutoAttack>(player).target, None);
        game.command(PlayerCommand::Attack(foe));
        game.steps(3);
    }
    game.set_health(foe, 0.0);
    game.steps(3);
    assert_eq!(game.get::<AutoAttack>(player).target, None);
    assert_eq!(game.get::<Order>(player), Order::None);
}

#[test]
fn stun_stops_the_weapon_but_silence_and_an_empty_mana_bar_do_not() {
    let mut game = Game::new();
    let player = game.player();
    let foe = game.dummy(ActorKind::Goblin, START + Vec2::X);
    let full = game.health(foe);
    game.apply(player, StatusId::Stunned.def());
    game.command(PlayerCommand::Attack(foe));
    game.seconds(1.2);
    assert_eq!(game.health(foe), full);
    game.apply(player, StatusId::Silenced.def());
    game.set(player, Mana::full(0.0));
    game.seconds(0.5);
    assert!(game.health(foe) < full);
}

#[test]
fn nobody_strikes_from_the_base_or_through_a_shield() {
    let mut game = Game::new();
    let player = game.player();
    let base = Team::Blue.base();
    game.set(player, Team::Blue);
    game.place(player, base);
    let foe = game.dummy(ActorKind::Goblin, base + Vec2::X);
    let full = game.health(foe);
    game.steps(2);
    assert!(game.has::<Shielded>(player));
    game.command(PlayerCommand::Attack(foe));
    game.steps(3);
    assert_eq!(game.health(foe), full);
    game.place(player, START);
    game.place(foe, START + Vec2::X);
    game.set(foe, Shielded);
    game.steps(3);
    assert!(!game.has::<Shielded>(player));
    assert_eq!(game.health(foe), full);
}

#[test]
fn a_spell_pauses_the_attack_without_forgetting_the_enemy() {
    let mut game = Game::new();
    let player = game.player();
    let at = START + Vec2::X;
    let foe = game.dummy(ActorKind::Goblin, at);
    let full = game.health(foe);
    game.command(PlayerCommand::Attack(foe));
    game.command(PlayerCommand::Cast {
        spell: SpellId::Thrust,
        aim: Aim {
            point: at,
            second_point: None,
            unit: Some(foe),
        },
    });
    game.steps(3);
    assert!(game.has::<Casting>(player));
    assert_eq!(game.health(foe), full);
    game.seconds(0.5);
    assert_eq!(game.get::<Order>(player), Order::Attack(foe));
    let after = game.health(foe);
    game.seconds(1.0);
    assert!(game.health(foe) < after);
}

#[test]
fn empty_hands_only_walk_close() {
    let mut game = Game::new();
    let player = game.player();
    let foe = game.dummy(ActorKind::Goblin, START + Vec2::X * 5.0);
    let full = game.health(foe);
    let weapon = game.weapon(player).unwrap();
    let hand = Place::Equipped(Slot::Weapon);
    assert!(game.inventory(player).discard(hand, weapon));
    game.steps(2);
    assert_eq!(game.get::<Arms>(player), Arms(None));
    game.command(PlayerCommand::Attack(foe));
    game.seconds(2.0);
    assert_ne!(game.get::<Position>(player).0, START);
    assert!(!game.get::<Mover>(player).is_moving());
    assert_eq!(game.health(foe), full);
    assert_eq!(game.get::<AutoAttack>(player).target, None);
}
