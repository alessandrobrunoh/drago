//! The dragon's fight, death, chest and return.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{
        Position,
        dragon::{Dragon, DragonPhase, DragonState, ENRAGED_SPELLS},
        player::PlayerCommand,
    },
    combat::{
        attack::AutoAttack,
        cast::{ActiveSpell, Aim, Cooldowns},
        damage::{Dead, Health, Shielded},
        mana::Mana,
        spells::{SpellId, StatusId},
    },
    items::{
        catalog::{ItemId, Slot},
        chest::{AtChest, Chest},
        inventory::{Place, SpellKey},
    },
};

const NEAR: Vec2 = Vec2::new(296.5, 300.5);

/// The player inside the arena, strong enough to survive the test.
fn fight() -> Game {
    let mut game = Game::new();
    let player = game.player();
    game.place(player, NEAR);
    game.set_health(player, 1e9);
    game.steps(3);
    game
}

fn phase(game: &Game) -> DragonPhase {
    game.resource::<DragonState>().phase
}

fn kill_dragon(game: &mut Game) {
    let dragon = game.dragon();
    game.set_health(dragon, 0.0);
    game.steps(2);
}

#[test]
fn the_chest_opens_only_after_the_death_animation() {
    let mut game = fight();
    assert!(!game.resource::<Chest>().is_unlocked);
    kill_dragon(&mut game);
    assert_eq!(phase(&game), DragonPhase::Dying);
    game.seconds(1.2);
    assert!(!game.resource::<Chest>().is_unlocked);
    game.seconds(0.5);
    assert_eq!(phase(&game), DragonPhase::Gone);
    let chest = game.resource::<Chest>();
    assert!(chest.is_unlocked);
    let items: Vec<ItemId> = chest.items.iter().flatten().map(|item| item.id).collect();
    assert_eq!(items[0], ItemId::DragonSpear);
    // After the two pieces, a cub is there only sometimes.
    let is_right = matches!(items[3..], [] | [ItemId::VharokCub]);
    assert!(is_right, "{items:?}");
}

#[test]
fn it_warns_at_55_seconds_and_returns_at_60() {
    let mut game = fight();
    kill_dragon(&mut game);
    game.seconds(54.5);
    assert_eq!(phase(&game), DragonPhase::Gone);
    game.seconds(1.0);
    assert_eq!(phase(&game), DragonPhase::Warning);
    game.seconds(4.0);
    assert_eq!(phase(&game), DragonPhase::Warning);
    game.seconds(1.0);
    assert_eq!(phase(&game), DragonPhase::Alive);
    let dragon = game.dragon();
    assert_eq!(game.get::<Health>(dragon).fraction(), 1.0);
    assert!(!game.resource::<Chest>().is_unlocked);
}

#[test]
fn an_open_chest_stays_usable_when_the_dragon_returns() {
    let mut game = fight();
    let player = game.player();
    game.place(player, ARENA.chest - Vec2::X * 1.2);
    kill_dragon(&mut game);
    game.seconds(2.0);
    game.command(PlayerCommand::OpenChest);
    game.seconds(59.0);
    assert_eq!(phase(&game), DragonPhase::Alive);
    assert!(!game.resource::<Chest>().is_unlocked);
    assert!(game.has::<AtChest>(player));

    game.command(PlayerCommand::CloseChest);
    game.command(PlayerCommand::OpenChest);
    game.steps(3);
    assert!(!game.has::<AtChest>(player));
}

#[test]
fn every_victory_fills_the_chest_again() {
    let mut game = fight();
    for _ in 0..2 {
        kill_dragon(&mut game);
        game.seconds(2.0);
        let mut chest = game.resource_mut::<Chest>();
        assert_eq!(chest.items[0].unwrap().id, ItemId::DragonSpear);
        chest.items = default();
        game.seconds(59.0);
    }
}

#[test]
fn the_spear_breathes_the_dragons_fire() {
    let spear = ItemId::DragonSpear.def().spells;
    let mut game = fight();
    let dragon = game.dragon();
    let known = drago_rules::actors::dragon::spells(&game.get::<Health>(dragon));
    assert!(known.contains(&spear[2][0]) && known.contains(&spear[0][0]));

    // From the chest to the hand, then the ultimate.
    kill_dragon(&mut game);
    game.seconds(2.0);
    let player = game.player();
    game.place(player, ARENA.chest - Vec2::X * 1.2);
    game.command(PlayerCommand::OpenChest);
    game.steps(3);
    game.command(PlayerCommand::MoveItem {
        from: Place::Chest(0),
        to: Place::Equipped(Slot::Weapon),
    });
    game.steps(3);
    let ultimate = game.inventory(player).spell(SpellKey::E, false).unwrap();
    assert_eq!(ultimate, SpellId::FireBreath);
    game.cast(player, ultimate, ARENA.center, None);
    game.seconds(1.1);
    let world = game.app.world_mut();
    let active = world.query::<&ActiveSpell>().single(world).unwrap();
    assert_eq!((active.spell, active.caster), (SpellId::FireBreath, player));
}

#[test]
fn it_uses_all_its_spells() {
    let mut game = fight();
    let dragon = game.dragon();
    let mut seen = Vec::new();
    for half in [false, true] {
        if half {
            game.set_health(dragon, 3000.0);
        }
        for _ in 0..400 {
            game.steps(6);
            let player = game.player();
            game.set_health(player, 1e9);
            let cooldowns = game.get::<Cooldowns>(dragon);
            for spell in ENRAGED_SPELLS {
                if !cooldowns.is_ready(*spell) && !seen.contains(spell) {
                    seen.push(*spell);
                }
            }
            let before_half = [SpellId::MeteorRain, SpellId::Roar];
            assert!(half || seen.iter().all(|spell| !before_half.contains(spell)));
        }
    }
    assert_eq!(seen.len(), ENRAGED_SPELLS.len(), "{seen:?}");
}

#[test]
fn leaving_the_arena_heals_the_dragon() {
    let mut game = fight();
    let dragon = game.dragon();
    game.set_health(dragon, 4000.0);
    let mut mana = game.get::<Mana>(dragon);
    mana.current = 0.0;
    game.set(dragon, mana);
    game.apply(dragon, StatusId::Exposed.def());
    let player = game.player();
    game.place(player, START);
    game.steps(3);
    assert_eq!(game.get::<Health>(dragon).fraction(), 1.0);
    assert!(!game.has_status(dragon, StatusId::Exposed.def()));
    assert_eq!(game.get::<Mana>(dragon).fraction(), 1.0);
    assert_eq!(game.get::<AutoAttack>(dragon).target, None);
    assert!(game.has::<Shielded>(dragon));
}

#[test]
fn it_cannot_be_hit_from_outside_the_arena() {
    let mut game = Game::new();
    let player = game.player();
    let dragon = game.dragon();
    game.place(dragon, ARENA.center - Vec2::X * 9.0);
    game.place(player, ARENA.center - Vec2::X * 15.0);
    game.steps(2);
    game.cast(player, SpellId::Arrow, ARENA.center, Some(dragon));
    game.seconds(0.6);
    assert_eq!(game.get::<Health>(dragon).fraction(), 1.0);
}

#[test]
fn dying_returns_to_the_start_with_the_same_items() {
    let mut game = fight();
    let player = game.player();
    let dragon = game.dragon();
    let chest = Chest::default();
    let bow = game.inventory(player).get(Place::Bag(0), &chest);
    game.set_health(dragon, 4000.0);
    game.apply(player, StatusId::Burning.def());
    game.set_health(player, 0.0);
    game.steps(3);
    assert!(game.has::<Dead>(player));
    assert_eq!(game.get::<Health>(dragon).fraction(), 1.0);

    game.seconds(3.2);
    assert!(!game.has::<Dead>(player));
    assert_eq!(game.get::<Position>(player).0, START);
    assert_eq!(game.get::<Health>(player).fraction(), 1.0);
    assert!(!game.has_status(player, StatusId::Burning.def()));
    let after = game.inventory(player).get(Place::Bag(0), &chest);
    assert_eq!(bow, after);
}

#[test]
fn it_never_leaves_its_arena() {
    let mut game = fight();
    let player = game.player();
    for angle in 0..12 {
        let edge = Vec2::from_angle(angle as f32 * 0.9) * 13.0;
        game.place(player, ARENA.center + edge);
        game.set_health(player, 1e9);
        game.seconds(2.0);
        let world = game.app.world_mut();
        let position = world
            .query_filtered::<&Position, With<Dragon>>()
            .single(world)
            .unwrap();
        assert!(position.0.distance(ARENA.center) < 8.0);
    }
}

#[test]
fn a_sword_and_leather_take_two_to_four_minutes() {
    let mut game = fight();
    let player = game.player();
    let dragon = game.dragon();
    game.command(PlayerCommand::Attack(dragon));
    // Keep the player alive to measure damage, not survival.
    for second in 1..=240 {
        game.set_health(player, 1e9);
        for _ in 0..5 {
            game.command(PlayerCommand::Cast {
                spell: SpellId::Thrust,
                aim: Aim {
                    point: game.get::<Position>(dragon).0,
                    unit: Some(dragon),
                },
            });
            game.seconds(0.2);
            if phase(&game) != DragonPhase::Alive {
                assert!(second >= 120, "only {second} seconds");
                return;
            }
        }
    }
    panic!("still {} health after four minutes", game.health(dragon));
}
