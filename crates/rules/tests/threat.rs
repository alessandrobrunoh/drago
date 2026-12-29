//! Enemies attack who hurts them most or heals their opponents, not who is
//! nearest.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{
        ActorKind,
        enemies::Minion,
        player::PlayerCommand,
        threat::{Prey, Threat},
    },
    combat::{
        attack::AutoAttack,
        cast::Aim,
        damage::{Health, Shielded},
        definition::{Dose, EffectKind},
        spells::{SpellId, StatusId},
        status::Given,
    },
    items::{
        catalog::{ItemId, Slot},
        inventory::{Inventory, Item, Place},
    },
    social::Party,
    world::grid::{Camp, Map},
};

const HOME: Vec2 = Vec2::new(START.x + 10.0, START.y);
const PLATE: [(Slot, ItemId); 4] = [
    (Slot::Weapon, ItemId::RunicFlamberge),
    (Slot::Helmet, ItemId::PlateHelmet),
    (Slot::Armor, ItemId::PlateArmor),
    (Slot::Shoes, ItemId::PlateBoots),
];

/// A goblin that never falls, with nobody around.
fn camp() -> (Game, Entity) {
    let mut map = Map::open(START, ARENA);
    map.camps.push(Camp {
        position: HOME,
        members: vec![ActorKind::Goblin],
    });
    let mut game = Game::on(map);
    let world = game.app.world_mut();
    let enemy = world
        .query_filtered::<Entity, With<Minion>>()
        .single(world)
        .unwrap();
    game.set(enemy, Health::full(1e5));
    let player = game.player();
    game.place(player, START - Vec2::X * 30.0);
    (game, enemy)
}

/// Somebody who does not fall either, next to the camp.
fn fighter(game: &mut Game, id: u64, offset: Vec2) -> Entity {
    let who = game.guest(id, HOME + offset);
    game.steps(1);
    game.set_health(who, 1e9);
    who
}

fn dress(game: &mut Game, who: Entity, clothes: &[(Slot, ItemId)]) {
    let mut inventory = Inventory::empty();
    for &(slot, item) in clothes {
        assert!(inventory.put(Place::Equipped(slot), Item::new(item)));
    }
    game.set(who, inventory);
    game.steps(2);
}

/// Long enough for the enemy to end a spell and look around again.
fn settle(game: &mut Game) {
    game.seconds(0.6);
}

fn target(game: &Game, enemy: Entity) -> Option<Entity> {
    game.get::<AutoAttack>(enemy).target
}

fn threat(game: &Game, enemy: Entity, who: Entity) -> Option<f32> {
    game.get::<Threat>(enemy).of(who)
}

fn lost(game: &Game, enemy: Entity) -> f32 {
    let health = game.get::<Health>(enemy);
    health.max - health.current
}

#[track_caller]
fn assert_close(value: Option<f32>, wanted: f32) {
    let value = value.expect("in the fight");
    assert!((value - wanted).abs() < 0.1, "{value} instead of {wanted}");
}

#[test]
fn who_hurts_more_is_attacked_even_from_farther() {
    let (mut game, enemy) = camp();
    let near = fighter(&mut game, 7, -Vec2::X);
    let far = fighter(&mut game, 8, Vec2::X * 6.0);
    settle(&mut game);
    assert_eq!(target(&game, enemy), Some(near));
    game.hit(near, SpellId::Slash, &[enemy], 30.0);
    game.hit(far, SpellId::Slash, &[enemy], 50.0);
    settle(&mut game);
    assert_eq!(target(&game, enemy), Some(far));
    assert_eq!(game.get::<Prey>(enemy), Prey(Some(far)));
    game.set_health(enemy, 0.0);
    game.steps(2);
    assert_eq!(game.get::<Prey>(enemy), Prey(None));
}

#[test]
fn a_little_more_threat_is_not_enough() {
    let (mut game, enemy) = camp();
    let first = fighter(&mut game, 7, -Vec2::X * 2.0);
    let second = fighter(&mut game, 8, Vec2::X * 2.0);
    game.hit(first, SpellId::Slash, &[enemy], 100.0);
    settle(&mut game);
    game.hit(second, SpellId::Slash, &[enemy], 115.0);
    settle(&mut game);
    assert_eq!(target(&game, enemy), Some(first));
    game.hit(second, SpellId::Slash, &[enemy], 10.0);
    settle(&mut game);
    assert_eq!(target(&game, enemy), Some(second));
}

#[test]
fn only_real_healing_in_the_same_fight_is_noticed() {
    let (mut game, enemy) = camp();
    let wounded = game.guest(7, HOME - Vec2::X * 6.0);
    let healer = game.guest(8, HOME - Vec2::X * 7.0);
    let stranger = game.guest(9, HOME - Vec2::X * 7.0 + Vec2::Y);
    for who in [wounded, healer, stranger] {
        game.set(who, Party(1));
    }
    game.steps(2);
    let full = game.get::<Health>(wounded).max;

    // Nobody fights yet.
    game.set_health(wounded, full - 500.0);
    game.affect(healer, wounded, EffectKind::Heal(40.0));
    game.steps(1);
    assert_eq!(threat(&game, enemy, healer), None);

    game.hit(wounded, SpellId::Slash, &[enemy], 50.0);
    game.steps(1);
    game.set_health(stranger, full - 500.0);
    game.affect(healer, stranger, EffectKind::Heal(40.0));
    game.steps(1);
    assert_eq!(threat(&game, enemy, healer), None, "another fight");
    game.set_health(wounded, full);
    game.affect(healer, wounded, EffectKind::Heal(40.0));
    game.steps(1);
    assert_eq!(threat(&game, enemy, healer), None, "nothing to heal");

    game.set_health(wounded, full - 500.0);
    game.affect(healer, wounded, EffectKind::Heal(40.0));
    let restored = game.health(wounded) - (full - 500.0);
    assert!(restored >= 40.0, "{restored}");
    game.steps(1);
    assert_close(threat(&game, enemy, healer), restored * 0.5);
}

#[test]
fn mace_and_plate_make_damage_more_threatening() {
    let (mut game, enemy) = camp();
    let tank = fighter(&mut game, 7, -Vec2::X * 6.0);
    dress(&mut game, tank, &PLATE);
    game.hit(tank, SpellId::Slash, &[enemy], 50.0);
    game.steps(1);
    assert_close(threat(&game, enemy, tank), lost(&game, enemy) * 1.5);
}

#[test]
fn the_threat_of_a_spell_is_added_as_it_is() {
    let (mut game, enemy) = camp();
    let tank = fighter(&mut game, 7, -Vec2::X * 6.0);
    dress(&mut game, tank, &PLATE);
    let shield = Dose::new(StatusId::Warded.def()).shielding(1000.0);
    game.give(enemy, enemy, shield, 1);
    game.hit(tank, SpellId::HeavyBlow, &[enemy], 26.0);
    game.steps(1);
    assert_eq!(lost(&game, enemy), 0.0);
    assert_close(threat(&game, enemy, tank), 200.0);

    game.seconds(5.5);
    assert!(!game.has_status(enemy, StatusId::Warded.def()));
    game.hit(tank, SpellId::HeavyBlow, &[enemy], 26.0);
    game.steps(1);
    let damage = lost(&game, enemy);
    assert!(damage > 0.0);
    assert_close(threat(&game, enemy, tank), 400.0 + damage * 1.5);
}

#[test]
fn what_hurts_later_counts_for_its_author() {
    let (mut game, enemy) = camp();
    let who = fighter(&mut game, 7, -Vec2::X * 6.0);
    game.give(enemy, who, Dose::new(StatusId::Burning.def()), 1);
    game.seconds(2.5);
    let burnt = lost(&game, enemy);
    assert!(burnt > 0.0);
    assert_close(threat(&game, enemy, who), burnt);

    game.seconds(3.0);
    let before = lost(&game, enemy);
    game.apply(who, StatusId::Thorny.def());
    game.seconds(3.0);
    let after = lost(&game, enemy);
    assert!(after > before, "it hurts itself on the thorns");
    assert_close(threat(&game, enemy, who), after);
}

/// Both use their auto attack and their Q, and the tank taunts once. The other
/// one starts first.
#[test]
fn a_tank_keeps_the_enemy_away_from_a_sword() {
    let (mut game, enemy) = camp();
    let tank = fighter(&mut game, 7, -Vec2::X * 1.5);
    let sword = fighter(&mut game, 8, Vec2::X * 1.5);
    dress(&mut game, tank, &PLATE);
    dress(
        &mut game,
        sword,
        &[
            (Slot::Weapon, ItemId::RunicSabre),
            (Slot::Helmet, ItemId::LeatherHelmet),
            (Slot::Armor, ItemId::LeatherJacket),
            (Slot::Shoes, ItemId::LeatherBoots),
        ],
    );
    let helmet = Place::Equipped(Slot::Helmet);
    game.inventory(tank).choose_spell(helmet, SpellId::Taunt);
    game.command_from(sword, PlayerCommand::Attack(enemy));
    game.seconds(0.5);
    let taunt = Aim {
        point: game.get::<drago_rules::actors::Position>(enemy).0,
        second_point: None,
        unit: None,
    };
    game.command_from(
        tank,
        PlayerCommand::Cast {
            spell: SpellId::Taunt,
            aim: taunt,
        },
    );
    game.seconds(0.5);
    game.command_from(tank, PlayerCommand::Attack(enemy));
    for round in 0..12 {
        let aim = Aim {
            point: game.get::<drago_rules::actors::Position>(enemy).0,
            second_point: None,
            unit: Some(enemy),
        };
        for (who, spell) in [(tank, SpellId::RunicSlice), (sword, SpellId::RunicSlice)] {
            game.command_from(who, PlayerCommand::Cast { spell, aim });
        }
        game.seconds(1.3);
        if round > 0 {
            assert_eq!(target(&game, enemy), Some(tank), "round {round}");
        }
    }
    let [tank, sword] = [tank, sword].map(|who| threat(&game, enemy, who).unwrap());
    // Nobody won because the other one did nothing.
    assert!(sword > 300.0 && tank > sword * 1.2, "{tank} and {sword}");
}

#[test]
fn who_runs_away_from_the_camp_is_skipped_not_forgotten() {
    let (mut game, enemy) = camp();
    let first = fighter(&mut game, 7, -Vec2::X * 2.0);
    let second = fighter(&mut game, 8, Vec2::X * 2.0);
    game.hit(first, SpellId::Slash, &[enemy], 100.0);
    game.hit(second, SpellId::Slash, &[enemy], 20.0);
    settle(&mut game);
    assert_eq!(target(&game, enemy), Some(first));
    game.place(first, HOME - Vec2::X * 15.5);
    settle(&mut game);
    assert_eq!(target(&game, enemy), Some(second));
    game.place(first, HOME - Vec2::X * 14.0);
    settle(&mut game);
    assert_eq!(target(&game, enemy), Some(first));
}

#[test]
fn death_the_city_and_the_way_home_empty_the_list() {
    let (mut game, enemy) = camp();
    let [first, second, third] = [(7, -1.0), (8, 1.0), (9, 2.0)]
        .map(|(id, side)| fighter(&mut game, id, Vec2::X * side * 2.0));
    for (who, amount) in [(first, 100.0), (second, 50.0), (third, 20.0)] {
        game.hit(who, SpellId::Slash, &[enemy], amount);
    }
    settle(&mut game);
    assert_eq!(target(&game, enemy), Some(first));
    game.set_health(first, 0.0);
    settle(&mut game);
    assert_eq!(threat(&game, enemy, first), None);
    assert_eq!(target(&game, enemy), Some(second));

    game.set(second, Shielded);
    settle(&mut game);
    assert_eq!(threat(&game, enemy, second), None);
    assert_eq!(target(&game, enemy), Some(third));

    game.place(third, HOME + Vec2::X * 40.0);
    settle(&mut game);
    assert_eq!(threat(&game, enemy, third), None);
    assert_eq!(target(&game, enemy), None);
    assert_eq!(lost(&game, enemy), 0.0);
}

#[test]
fn the_dragon_follows_its_list_inside_the_arena() {
    let mut game = Game::new();
    let dragon = game.dragon();
    let near = game.guest(7, ARENA.center - Vec2::X * 3.0);
    let far = game.guest(8, ARENA.center + Vec2::X * 8.0);
    game.steps(3);
    for who in [near, far] {
        game.set_health(who, 1e9);
    }
    assert_eq!(target(&game, dragon), Some(near));
    game.hit(far, SpellId::Slash, &[dragon], 50.0);
    game.steps(3);
    assert_eq!(target(&game, dragon), Some(far));

    let taunt = Dose::new(StatusId::Taunted.def());
    assert_eq!(game.give(dragon, near, taunt, 1), Given::Refused);
    game.steps(3);
    assert_eq!(target(&game, dragon), Some(far));

    let outside = ARENA.center + Vec2::X * (ARENA.radius + 5.0);
    game.place(far, outside);
    game.steps(3);
    assert_eq!(target(&game, dragon), Some(near));
    assert!(threat(&game, dragon, far).is_some());

    // The fight starts over when nobody is left.
    game.place(near, outside);
    game.steps(3);
    assert_eq!(target(&game, dragon), None);
    assert_eq!(threat(&game, dragon, far), None);
}
