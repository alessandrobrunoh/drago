//! Light and dark in the lighthouse: who is seen, the braziers, and the great
//! moth that follows them.

mod common;

use bevy::prelude::*;
use common::Game;
use drago_content::{DungeonId, definition::MOST_FLOORS};
use drago_rules::{
    actors::{Actor, ActorKind, Position, enemies::Minion, player::Order},
    combat::{
        attack::AutoAttack,
        damage::{Health, Shielded},
    },
    dungeons::{
        Belongs, Boss, Dungeon, Fixture, Inside, Phase, Slot, Storey,
        lighthouse::{Shade, braziers::Flame, light::Glowing},
    },
    social::Party,
};

const LIT: Fixture = Fixture::Brazier { is_lit: true };
const OUT: Fixture = Fixture::Brazier { is_lit: false };

fn lighthouse() -> Slot {
    Slot::all()
        .find(|slot| slot.dungeon() == DungeonId::Lighthouse)
        .expect("every dungeon has a slot")
}

/// The player on the free floor of the landing, in the dark: without a copy
/// there are neither braziers nor enemies.
fn in_the_dark() -> (Game, Entity, Vec2) {
    let mut game = Game::new();
    let at = lighthouse().first().corner().as_vec2() + Vec2::new(5.5, 9.5);
    let player = game.player();
    game.set(player, Position(at));
    game.steps(2);
    (game, player, at)
}

fn brazier(game: &mut Game, fixture: Fixture, at: Vec2) -> Entity {
    let world = game.app.world_mut();
    world.spawn((fixture, Position(at))).id()
}

fn is_seen(game: &Game, who: Entity, by: Entity) -> bool {
    game.get::<Shade>(who).is_seen_by(by)
}

#[test]
fn only_who_is_close_is_seen_in_the_dark() {
    let (mut game, player, at) = in_the_dark();
    let near = game.dummy(ActorKind::Goblin, at + Vec2::new(2.0, 0.0));
    let far = game.dummy(ActorKind::Goblin, at + Vec2::new(4.0, 0.0));
    game.steps(1);
    assert!(is_seen(&game, near, player));
    assert!(!is_seen(&game, far, player));
}

#[test]
fn a_lit_brazier_shows_who_stands_next_to_it() {
    let (mut game, player, at) = in_the_dark();
    let far = at + Vec2::new(12.0, 0.0);
    let enemy = game.dummy(ActorKind::Goblin, far);
    let fire = brazier(&mut game, LIT, far + Vec2::new(5.0, 0.0));
    game.steps(1);
    assert!(is_seen(&game, enemy, player));
    game.set(fire, OUT);
    game.steps(1);
    assert!(!is_seen(&game, enemy, player));
}

#[test]
fn companions_are_always_seen() {
    let (mut game, player, at) = in_the_dark();
    // A person of their own: a party of one is dissolved.
    let friend = game.guest(1, at + Vec2::new(10.0, 0.0));
    game.steps(1);
    assert!(!is_seen(&game, friend, player));
    for who in [player, friend] {
        game.set(who, Party(7));
    }
    game.steps(1);
    assert!(is_seen(&game, friend, player));
}

#[test]
fn who_fights_shines_for_a_moment() {
    let (mut game, player, at) = in_the_dark();
    let far = at + Vec2::new(9.0, 0.0);
    let a = game.dummy(ActorKind::Goblin, far);
    let b = game.dummy(ActorKind::Player, far + Vec2::new(1.0, 0.0));
    game.steps(1);
    assert!(!is_seen(&game, a, player));
    let mut attack = AutoAttack::default();
    attack.target = Some(b);
    game.set(a, attack);
    game.steps(2);
    assert!(game.has::<Glowing>(a) && game.has::<Glowing>(b));
    assert!(is_seen(&game, a, player) && is_seen(&game, b, player));
}

#[test]
fn an_order_ends_when_its_target_is_lost() {
    let (mut game, player, at) = in_the_dark();
    let enemy = game.dummy(ActorKind::Goblin, at + Vec2::new(6.0, 0.0));
    game.steps(1);
    game.set(player, Order::Attack(enemy));
    game.steps(2);
    assert_eq!(game.get::<Order>(player), Order::None);
}

#[test]
fn a_click_lights_a_brazier_and_another_puts_it_out() {
    let (mut game, player, at) = in_the_dark();
    let fire = brazier(&mut game, OUT, at + Vec2::new(1.0, 0.0));
    game.set(player, Order::Use(fire));
    game.seconds(1.2);
    assert_eq!(game.get::<Fixture>(fire), OUT);
    game.seconds(0.5);
    assert_eq!(game.get::<Fixture>(fire), LIT);
    assert!(game.has::<Flame>(fire));
    game.set(player, Order::Use(fire));
    game.seconds(0.7);
    assert_eq!(game.get::<Fixture>(fire), OUT);
}

/// A copy where only the boss is left, with the player in its room.
fn in_the_lamp_room() -> (Game, Entity, Entity) {
    let mut game = Game::new();
    let slot = lighthouse();
    let home = slot.lair().boss;
    let world = game.app.world_mut();
    world.spawn(Dungeon {
        slot,
        phase: Phase::Open,
        left: [0; MOST_FLOORS],
        reached: slot.last().level,
    });
    let boss = world
        .spawn((
            Actor::new(ActorKind::GreatMoth, home),
            Minion::new(None, home),
            Boss {
                slot,
                home,
                arena: DungeonId::Lighthouse.def().arena,
            },
            Shielded,
            Belongs(slot),
        ))
        .id();
    let player = game.player();
    let way_back = game.get::<Position>(player).0;
    game.set(player, Inside { slot, way_back });
    game.set(player, Position(home + Vec2::new(0.0, 11.0)));
    game.steps(3);
    (game, player, boss)
}

/// Braziers of the room of the boss.
fn around(game: &mut Game, boss: Entity) -> Vec<(Entity, Vec2)> {
    let room = game.get::<Boss>(boss);
    let world = game.app.world_mut();
    world
        .query::<(Entity, &Fixture, &Position)>()
        .iter(world)
        .filter(|(_, fixture, at)| {
            matches!(fixture, Fixture::Brazier { .. }) && at.0.distance(room.home) <= room.arena
        })
        .map(|(entity, _, at)| (entity, at.0))
        .collect()
}

#[test]
fn each_floor_of_a_new_copy_has_one_light_at_its_arrival() {
    let (mut game, _, boss) = in_the_lamp_room();
    assert_eq!(around(&mut game, boss).len(), 5);
    let world = game.app.world_mut();
    let lit: Vec<Vec2> = world
        .query::<(&Fixture, &Position)>()
        .iter(world)
        .filter(|(fixture, _)| **fixture == LIT)
        .map(|(_, at)| at.0)
        .collect();
    assert_eq!(lit.len(), lighthouse().storeys().count());
    for storey in lighthouse().storeys() {
        let mut here = lit.iter().filter(|at| Storey::at(**at) == Some(storey));
        let gap = here.next().unwrap().distance(storey.layout().arrival);
        assert!(gap < 8.0, "{gap} tiles from the arrival of {storey:?}");
        assert_eq!(here.next(), None);
    }
}

#[test]
fn the_great_moth_goes_to_the_last_light() {
    let (mut game, player, boss) = in_the_lamp_room();
    // The last one is the farthest from the player, or it would go for them.
    let from = game.get::<Position>(player).0;
    let mut fires = around(&mut game, boss);
    fires.sort_by(|(_, a), (_, b)| a.distance(from).total_cmp(&b.distance(from)));
    let ((first, _), (last, at)) = (fires[0], fires[4]);
    for (fire, age) in [(first, 5.0), (last, 0.0)] {
        game.set(fire, LIT);
        game.set(fire, Flame(age));
    }
    game.seconds(5.0);
    let gap = game.get::<Position>(boss).0.distance(at);
    assert!(gap < 4.0, "it is {gap} tiles away from its flame");
}

#[test]
fn the_great_moth_heals_in_the_dark() {
    let (mut game, _, boss) = in_the_lamp_room();
    let full = game.get::<Health>(boss).max;
    game.set_health(boss, full * 0.8);
    game.seconds(5.0);
    let health = game.health(boss);
    assert!(health > full * 0.8 && health < full * 0.85);
}

#[test]
fn left_alone_the_great_moth_starts_over_in_the_dark() {
    let (mut game, player, boss) = in_the_lamp_room();
    for (fire, _) in around(&mut game, boss) {
        game.set(fire, LIT);
        game.set(fire, Flame(0.0));
    }
    game.steps(3);
    game.set(player, Position(lighthouse().last().layout().arrival));
    game.steps(3);
    assert!(game.has::<Shielded>(boss));
    for (fire, _) in around(&mut game, boss) {
        assert_eq!(game.get::<Fixture>(fire), OUT);
    }
}
