//! The animals: calling them, riding them and leaving them on the ground.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{
        ActorKind, Mover, Position,
        enemies::Minion,
        player::{Order, PlayerCommand},
    },
    combat::{
        attack::AutoAttack,
        cast::{Aim, Casting, Cooldowns},
        damage::{Dead, Health},
        fight::InCombat,
        spells::{SpellId, StatusId},
        stats::Sheet,
    },
    config::{COMBAT_TIME, MOUNT_RANGE, REMOUNT_TIME},
    items::{
        catalog::{ItemId, NpcId, Slot},
        chest::Chest,
        drops::loot,
        inventory::{Item, Place},
    },
    mounts::{Calling, Near, Parked, Riding},
    world::{
        grid::{Camp, Map},
        random::Rng,
    },
};

const SADDLE: Place = Place::Equipped(Slot::Mount);

fn call(game: &mut Game) {
    game.command(PlayerCommand::Mount);
    game.steps(3);
}

/// The player, on the animal it has equipped.
fn rider() -> (Game, Entity) {
    let mut game = Game::new();
    let player = game.player();
    ride(&mut game, player);
    (game, player)
}

fn ride(game: &mut Game, player: Entity) {
    call(game);
    let left = game.get::<Calling>(player).remaining();
    game.seconds(f64::from(left) + 0.05);
    assert!(game.has::<Riding>(player));
}

/// Animals waiting on the ground.
fn parked(game: &mut Game) -> Vec<Vec2> {
    let world = game.app.world_mut();
    let mut animals = world.query_filtered::<&Position, With<Parked>>();
    animals.iter(world).map(|position| position.0).collect()
}

/// A goblin next to the player hits it.
fn hit(game: &mut Game, player: Entity) {
    let at = game.get::<Position>(player).0;
    let goblin = game.dummy(ActorKind::Goblin, at + Vec2::X);
    game.cast(goblin, SpellId::Slash, at, None);
    game.seconds(0.8);
    game.app.world_mut().despawn(goblin);
}

#[test]
fn an_animal_takes_its_time_to_come() {
    let mut game = Game::new();
    let player = game.player();
    call(&mut game);
    game.seconds(2.8);
    assert!(game.has::<Calling>(player) && !game.has::<Riding>(player));
    assert!(game.get::<Calling>(player).progress() > 0.9);
    game.seconds(0.3);
    assert!(!game.has::<Calling>(player));
    let riding = game.get::<Riding>(player);
    assert_eq!(riding.animal, ItemId::Horse);
    assert_eq!(riding.health, Health::full(300.0));

    // Left where it is, it is ready sooner.
    call(&mut game);
    assert!(!game.has::<Riding>(player));
    assert_eq!(parked(&mut game), [START]);
    assert_eq!(game.get::<Near>(player), Near(START));
    call(&mut game);
    game.seconds(f64::from(REMOUNT_TIME) - 0.2);
    assert!(!game.has::<Riding>(player));
    game.seconds(0.3);
    assert!(game.has::<Riding>(player) && !game.has::<Near>(player));
    assert!(parked(&mut game).is_empty());
}

#[test]
fn doing_something_else_stops_the_call() {
    let far = START + Vec2::X * 5.0;
    let aim = Aim {
        point: far,
        second_point: None,
        unit: None,
    };
    let spell = SpellId::RunicOverhead;
    for command in [
        PlayerCommand::MoveTo(far),
        PlayerCommand::Cast { spell, aim },
        PlayerCommand::Stop,
        PlayerCommand::Talk(NpcId::Crafter),
        PlayerCommand::Gather(IVec2::splat(100)),
        PlayerCommand::Mount,
    ] {
        let mut game = Game::new();
        let player = game.player();
        game.hold_wooden_sword(player);
        call(&mut game);
        assert!(game.has::<Calling>(player));
        game.command(command);
        game.steps(3);
        assert!(!game.has::<Calling>(player), "{command:?}");
        game.seconds(3.0);
        assert!(!game.has::<Riding>(player), "{command:?}");
    }

    // A blow and a stun do the same.
    let mut game = Game::new();
    let player = game.player();
    call(&mut game);
    hit(&mut game, player);
    assert!(game.has::<InCombat>(player) && !game.has::<Calling>(player));

    let mut game = Game::new();
    let player = game.player();
    call(&mut game);
    game.apply(player, StatusId::Stunned.def());
    game.steps(2);
    assert!(!game.has::<Calling>(player));
}

#[test]
fn holding_the_button_waits_for_the_animal() {
    let mut game = Game::new();
    let player = game.player();
    game.command(PlayerCommand::MoveTo(START + Vec2::Y * 9.0));
    game.steps(10);
    call(&mut game);
    let at = game.get::<Position>(player).0;
    for _ in 0..58 {
        game.command(PlayerCommand::KeepMoving(START + Vec2::X * 5.0));
        game.steps(3);
        assert_eq!(game.get::<Position>(player).0, at, "it must stand still");
    }
    game.seconds(0.4);
    assert!(game.has::<Riding>(player));
    assert!(game.get::<Mover>(player).is_moving());
}

#[test]
fn the_animal_waits_only_inside_its_circle() {
    let (mut game, player) = rider();
    call(&mut game);
    game.place(player, START + Vec2::X * (MOUNT_RANGE - 0.1));
    game.steps(3);
    assert_eq!(parked(&mut game).len(), 1);
    game.place(player, START + Vec2::X * (MOUNT_RANGE + 0.1));
    game.steps(3);
    assert!(parked(&mut game).is_empty() && !game.has::<Near>(player));
    // Coming back is too late.
    game.place(player, START);
    call(&mut game);
    assert!(game.get::<Calling>(player).remaining() > 2.5);
}

#[test]
fn nobody_gets_on_during_a_fight() {
    let (mut game, player) = rider();
    call(&mut game);
    game.set(player, InCombat::default());
    game.steps(1);
    call(&mut game);
    assert!(!game.has::<Calling>(player), "the animal is right there");

    game.seconds(f64::from(COMBAT_TIME) - 1.0);
    let at = game.get::<Position>(player).0;
    let goblin = game.dummy(ActorKind::Goblin, at + Vec2::X);
    game.cast(goblin, SpellId::Slash, at, None);
    game.seconds(2.0);
    call(&mut game);
    assert!(
        !game.has::<Calling>(player),
        "the blow starts the wait again"
    );
    // With nobody left to fight there is nothing to wait for.
    game.app.world_mut().despawn(goblin);
    game.steps(2);
    ride(&mut game, player);
}

#[test]
fn the_animal_takes_the_blows() {
    let (mut game, player) = rider();
    let before = game.health(player);
    hit(&mut game, player);
    assert_eq!(game.health(player), before);
    let left = game.get::<Riding>(player).health;
    assert!(left.current < left.max);
    assert!(game.has::<InCombat>(player));

    // What is too much for the animal is lost.
    let weak = Riding {
        animal: ItemId::Horse,
        health: Health {
            current: 1.0,
            max: 300.0,
        },
    };
    game.set(player, weak);
    hit(&mut game, player);
    assert!(!game.has::<Riding>(player));
    assert_eq!(game.health(player), before);
    assert!(!game.has::<Dead>(player));
    assert!(parked(&mut game).is_empty());

    // The next one is in good health.
    game.seconds(f64::from(COMBAT_TIME));
    ride(&mut game, player);
    assert_eq!(game.get::<Riding>(player).health, Health::full(300.0));
}

#[test]
fn getting_off_does_not_heal_the_animal() {
    let (mut game, player) = rider();
    let wounded = |game: &mut Game| {
        let health = Health {
            current: 30.0,
            max: 300.0,
        };
        let animal = ItemId::Horse;
        game.set(player, Riding { animal, health });
    };
    let health = |game: &Game| game.get::<Riding>(player).health.current;
    wounded(&mut game);
    call(&mut game);
    ride(&mut game, player);
    // Nine points each second, in the saddle and out of it.
    assert!((30.0..=60.0).contains(&health(&game)), "{}", health(&game));

    // Neither does putting it in the bag.
    wounded(&mut game);
    let bag = game.inventory(player).first_free().unwrap();
    assert!(game.inventory(player).swap(SADDLE, bag, None));
    game.steps(3);
    assert!(!game.has::<Riding>(player));
    assert!(game.inventory(player).swap(bag, SADDLE, None));
    ride(&mut game, player);
    assert!((30.0..=80.0).contains(&health(&game)), "{}", health(&game));

    game.seconds(40.0);
    assert_eq!(health(&game), 300.0);
}

#[test]
fn in_the_saddle_the_equipment_has_no_spells() {
    let (mut game, player) = rider();
    game.hold_wooden_sword(player);
    for spell in [SpellId::RunicOverhead, SpellId::VitalShield] {
        game.command(PlayerCommand::Cast {
            spell,
            aim: Aim {
                point: START + Vec2::X,
                second_point: None,
                unit: None,
            },
        });
        game.steps(4);
        assert!(!game.has::<Casting>(player));
        assert!(game.get::<Cooldowns>(player).is_ready(spell));
    }
    // A spell that waits for its turn is forgotten too.
    call(&mut game);
    game.seconds(0.2);
    assert!(!game.has::<Casting>(player));
}

#[test]
fn a_rider_follows_the_enemy_and_strikes_once_on_foot() {
    let (mut game, player) = rider();
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X * 12.0);
    game.command(PlayerCommand::Attack(goblin));
    game.seconds(2.5);
    let distance = game.get::<Position>(player).0.x - START.x;
    assert!((9.0..12.0).contains(&distance), "{distance}");
    assert_eq!(game.get::<Order>(player), Order::Attack(goblin));
    let before = game.health(goblin);
    assert_eq!(game.get::<Health>(goblin).fraction(), 1.0);
    call(&mut game);
    game.seconds(1.0);
    assert!(game.health(goblin) < before);
}

#[test]
fn riding_is_faster() {
    let (mut game, player) = rider();
    // The boots give a twentieth more.
    let speed = |game: &Game| game.get::<Sheet>(player).0.speed;
    assert!((speed(&game) - 7.0).abs() < 1e-3, "{}", speed(&game));
    let bag = game.inventory(player).first_free().unwrap();
    let boots = Place::Equipped(Slot::Shoes);
    assert!(game.inventory(player).swap(boots, bag, None));
    game.steps(2);
    assert!((speed(&game) - 6.8).abs() < 1e-3, "{}", speed(&game));
    call(&mut game);
    assert!((speed(&game) - 4.0).abs() < 1e-3, "{}", speed(&game));
}

/// The player with another animal, and without the boots.
fn owner(animal: ItemId) -> (Game, Entity) {
    let mut game = Game::new();
    let player = game.player();
    let mut inventory = game.inventory(player);
    let bag = inventory.first_free().unwrap();
    assert!(inventory.add(Item::new(animal)));
    assert!(inventory.swap(bag, SADDLE, None));
    let free = inventory.first_free().unwrap();
    assert!(inventory.swap(Place::Equipped(Slot::Shoes), free, None));
    game.steps(2);
    (game, player)
}

#[test]
fn the_wolf_is_the_fastest_and_the_frailest() {
    let (mut game, player) = owner(ItemId::FrostWolf);
    call(&mut game);
    game.seconds(2.8);
    assert!(!game.has::<Riding>(player));
    game.seconds(0.3);
    let riding = game.get::<Riding>(player);
    assert_eq!(riding.animal, ItemId::FrostWolf);
    assert_eq!(riding.health, Health::full(150.0));
    assert!((game.get::<Sheet>(player).0.speed - 8.0).abs() < 1e-3);
}

#[test]
fn one_small_enemy_in_a_hundred_leaves_a_wolf() {
    let mut rng = Rng::new(7);
    let rolls = 100_000;
    let wolves = (0..rolls)
        .flat_map(|_| loot(ActorKind::Goblin, &mut rng).1)
        .filter(|item| item.id == ItemId::FrostWolf)
        .count();
    assert!((900..1100).contains(&wolves), "{wolves}");
}

#[test]
fn the_cub_is_slow_to_come_and_strong() {
    let (mut game, player) = owner(ItemId::VharokCub);
    call(&mut game);
    game.seconds(4.8);
    assert!(!game.has::<Riding>(player));
    game.seconds(0.3);
    assert_eq!(game.get::<Riding>(player).health, Health::full(500.0));
    assert!((game.get::<Sheet>(player).0.speed - 6.0).abs() < 1e-3);
}

#[test]
fn the_cub_fights_with_its_own_spells() {
    let (mut game, player) = owner(ItemId::VharokCub);
    game.hold_wooden_sword(player);
    ride(&mut game, player);
    let aim = Aim {
        point: START + Vec2::X * 2.0,
        second_point: None,
        unit: None,
    };
    // Only its own, even if the game of a player asks for others.
    for spell in [
        SpellId::RunicOverhead,
        SpellId::VitalShield,
        SpellId::FireBreath,
    ] {
        game.command(PlayerCommand::Cast { spell, aim });
        game.steps(4);
        assert!(!game.has::<Casting>(player), "{spell:?}");
        assert!(game.get::<Cooldowns>(player).is_ready(spell), "{spell:?}");
    }
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.0);
    let mut sheet = game.get::<Sheet>(goblin);
    sheet.0.physical_defence = 0.0;
    sheet.0.magic_defence = 0.0;
    game.set(goblin, sheet);
    for (spell, damage) in [
        (SpellId::CubClaw, 75.0),
        (SpellId::WingBeat, 80.0),
        (SpellId::Flame, 360.0),
    ] {
        game.set_health(goblin, 1e6);
        game.command(PlayerCommand::Cast { spell, aim });
        game.seconds(2.6);
        let lost = 1e6 - game.health(goblin);
        assert!((lost - damage).abs() < damage * 0.2, "{spell:?}: {lost}");
        assert!(game.has::<Riding>(player));
    }
    // The spear of its father recharges apart.
    let cooldowns = game.get::<Cooldowns>(player);
    assert!(!cooldowns.is_ready(SpellId::Flame));
    assert!(cooldowns.is_ready(SpellId::FireBreath));
}

#[test]
fn one_chest_in_ten_holds_a_cub() {
    let mut rng = Rng::new(7);
    let mut chest = Chest::default();
    let rolls = 100_000;
    let cubs = (0..rolls)
        .filter(|_| {
            chest.refill(&mut rng);
            chest.items[3].is_some_and(|item| item.id == ItemId::VharokCub)
        })
        .count();
    assert!((9_500..10_500).contains(&cubs), "{cubs}");
}

#[test]
fn an_animal_without_its_player_goes_away() {
    // Another place in the inventory.
    let (mut game, player) = rider();
    call(&mut game);
    let bag = game.inventory(player).first_free().unwrap();
    assert!(game.inventory(player).swap(SADDLE, bag, None));
    game.steps(3);
    assert!(parked(&mut game).is_empty() && !game.has::<Near>(player));
    call(&mut game);
    assert!(!game.has::<Calling>(player), "there is nothing to call");

    // Death.
    let (mut game, player) = rider();
    call(&mut game);
    game.slay(player);
    game.steps(3);
    assert!(parked(&mut game).is_empty() && !game.has::<Near>(player));

    // Death in the saddle: nobody wakes up riding.
    let (mut game, player) = rider();
    game.slay(player);
    game.steps(4);
    assert!(!game.has::<Riding>(player));

    // Leaving the world.
    let (mut game, _) = rider();
    let guest = game.guest(7, START + Vec2::Y * 3.0);
    game.steps(2);
    game.command_from(guest, PlayerCommand::Mount);
    game.seconds(3.2);
    game.command_from(guest, PlayerCommand::Mount);
    game.steps(3);
    assert_eq!(parked(&mut game).len(), 1);
    game.app.world_mut().despawn(guest);
    game.steps(3);
    assert!(parked(&mut game).is_empty());
}

/// Where the camp of [`chased`] is: within sight of the start.
const CAMP: Vec2 = Vec2::new(START.x + 6.0, START.y);

/// A goblin that has just noticed the player, and never falls.
fn chased() -> (Game, Entity, Entity) {
    let mut map = Map::open(START, ARENA);
    map.camps.push(Camp {
        position: CAMP,
        members: vec![ActorKind::Goblin],
    });
    let mut game = Game::on(map);
    let player = game.player();
    let world = game.app.world_mut();
    let goblin = world
        .query_filtered::<Entity, With<Minion>>()
        .single(world)
        .expect("one goblin");
    game.set(goblin, Health::full(1e5));
    game.steps(3);
    assert_eq!(prey(&game, goblin), Some(player));
    (game, player, goblin)
}

fn prey(game: &Game, enemy: Entity) -> Option<Entity> {
    game.get::<AutoAttack>(enemy).target
}

/// In the saddle at once, without waiting for the animal.
fn mount_now(game: &mut Game, player: Entity) {
    let riding = Riding {
        animal: ItemId::Horse,
        health: Health::full(300.0),
    };
    game.set(player, riding);
    game.steps(2);
}

#[test]
fn small_enemies_forget_who_gets_on_an_animal() {
    let (mut game, player, goblin) = chased();
    mount_now(&mut game, player);
    assert_eq!(prey(&game, goblin), None);

    // Back at home it still sees the rider, and leaves them alone.
    game.seconds(4.0);
    assert!(game.get::<Position>(goblin).0.distance(CAMP) < 0.6);
    assert_eq!(prey(&game, goblin), None);

    // After being out of its sight, the rider is noticed as anybody.
    game.place(player, START - Vec2::X * 20.0);
    game.seconds(1.0);
    game.place(player, START);
    game.seconds(0.5);
    assert_eq!(prey(&game, goblin), Some(player));
}

#[test]
fn a_rider_who_hurts_an_enemy_is_attacked_again() {
    let (mut game, player, goblin) = chased();
    mount_now(&mut game, player);
    game.hit(player, SpellId::Slash, &[goblin], 20.0);
    game.seconds(0.5);
    assert_eq!(prey(&game, goblin), Some(player));
}

#[test]
fn a_companion_on_foot_keeps_the_enemy() {
    let (mut game, player, goblin) = chased();
    let guest = game.guest(7, START + Vec2::Y * 2.0);
    game.steps(2);
    mount_now(&mut game, player);
    game.seconds(0.5);
    assert_eq!(prey(&game, goblin), Some(guest));
}
