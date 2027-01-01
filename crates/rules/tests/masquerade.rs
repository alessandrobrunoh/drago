//! The court of the masks, and the faces that its boss steals.

mod common;

use bevy::prelude::*;
use common::Game;
use drago_content::definition::MOST_FLOORS;
use drago_rules::{
    actors::{
        Actor, ActorKind, Position,
        enemies::{Fleeting, Minion, Tactics},
    },
    combat::{
        cast::{Channeling, Cooldowns},
        damage::{Health, Shielded},
        spells::{SpellId, StatusId},
        status::Statuses,
    },
    dungeons::{
        Belongs, Boss, Dungeon, DungeonId, Inside, Phase, Slot,
        masquerade::{Gaze, Guise},
    },
    items::{
        catalog::{self, ItemId},
        inventory::{Held, Place},
    },
};

/// Longer than the wait before the first theft, stare included.
const FIRST_THEFT: f64 = 9.5;

fn court() -> Slot {
    Slot::all()
        .find(|slot| slot.dungeon() == DungeonId::Masquerade)
        .unwrap()
}

/// The ballroom, with every mask already dead.
fn ballroom() -> (Game, Entity) {
    let mut game = Game::new();
    let slot = court();
    let home = slot.lair().boss;
    let world = game.app.world_mut();
    world.spawn(Dungeon {
        slot,
        phase: Phase::Open,
        left: [0; MOST_FLOORS],
        reached: slot.last().level,
    });
    let boss = world.spawn((
        Actor::new(ActorKind::Faceless, home),
        Minion::new(None, home),
        Boss {
            slot,
            home,
            arena: slot.dungeon().def().arena,
        },
        Shielded,
        Belongs(slot),
    ));
    let boss = boss.id();
    (game, boss)
}

/// Somebody in the ballroom who does not fall during the test.
fn dancer(game: &mut Game, id: u64, offset: Vec2) -> Entity {
    let slot = court();
    let dancer = game.guest(id, slot.lair().boss + offset);
    game.set(
        dancer,
        Inside {
            slot,
            way_back: common::START,
        },
    );
    dancer
}

/// Keeps everybody alive while the time goes on.
fn wait(game: &mut Game, seconds: f64, people: &[Entity]) {
    for _ in 0..(seconds * 4.0).ceil() as usize {
        for &person in people {
            if game.app.world().get_entity(person).is_ok() {
                let max = game.get::<Health>(person).max;
                game.set_health(person, max);
            }
        }
        game.seconds(0.25);
    }
}

#[test]
fn a_mask_has_the_weapon_and_the_name_of_a_player() {
    let mut game = Game::new();
    let slot = court();
    let (kind, home) = slot.first().layout().mobs[0];
    let mask = (
        Actor::new(kind, home),
        Minion::new(None, home),
        Belongs(slot),
    );
    let mask = game.app.world_mut().spawn(mask).id();
    game.steps(2);
    assert!(game.get::<Held>(mask).0.is_some());
    assert!(!game.get::<Guise>(mask).0.is_empty());
}

#[test]
fn it_stares_then_wears_the_face_of_its_foe() {
    let (mut game, boss) = ballroom();
    let foe = dancer(&mut game, 7, Vec2::X * 3.0);
    let mut was_warned = false;
    for _ in 0..40 {
        wait(&mut game, 0.25, &[foe]);
        was_warned |= game.has::<Gaze>(boss);
        if game.has::<Guise>(boss) {
            break;
        }
    }
    assert!(was_warned);
    assert_eq!(game.get::<Guise>(boss).0, "Ospite 7");
    assert_eq!(game.get::<Held>(boss).0, Some(ItemId::RunicSabre));
    let spells = game.get::<Tactics>(boss).spells.unwrap();
    assert!(spells.len() > 1 && spells.contains(&SpellId::MirrorCut));
    // Nothing is missing from who was robbed.
    assert_eq!(game.weapon(foe), Some(ItemId::RunicSabre));

    for _ in 0..60 {
        wait(&mut game, 0.25, &[foe]);
        if !game.has::<Guise>(boss) {
            break;
        }
    }
    assert!(!game.has::<Guise>(boss));
    assert_eq!(game.get::<Held>(boss).0, None);
    assert!(game.has_status(boss, StatusId::Unmasked.def()));
}

#[test]
fn a_face_goes_away_with_its_owner() {
    let (mut game, boss) = ballroom();
    let foe = dancer(&mut game, 7, Vec2::X * 3.0);
    wait(&mut game, FIRST_THEFT, &[foe]);
    assert!(game.has::<Guise>(boss));
    // Somebody else goes on with the fight.
    let other = dancer(&mut game, 8, Vec2::X * -3.0);
    game.steps(1);
    game.app.world_mut().entity_mut(foe).despawn();
    game.steps(2);
    assert!(!game.has::<Guise>(boss));
    assert!(!game.has::<Shielded>(boss));
    wait(&mut game, 1.0, &[other]);
}

#[test]
fn empty_hands_do_not_stop_it() {
    let (mut game, boss) = ballroom();
    let foe = dancer(&mut game, 7, Vec2::X * 2.0);
    let worn = [
        drago_rules::items::catalog::Slot::Weapon,
        drago_rules::items::catalog::Slot::Helmet,
        drago_rules::items::catalog::Slot::Armor,
        drago_rules::items::catalog::Slot::Shoes,
    ];
    for slot in worn {
        let place = drago_rules::items::inventory::Place::Equipped(slot);
        let id = game.inventory(foe).equipped(slot).unwrap().id;
        assert!(game.inventory(foe).discard(place, id));
    }
    wait(&mut game, FIRST_THEFT, &[foe]);
    assert_eq!(game.get::<Held>(boss).0, None);
    let spells = game.get::<Tactics>(boss).spells;
    assert_eq!(spells, Some(vec![SpellId::MirrorCut]));
    let max = game.get::<Health>(foe).max;
    let mut was_hurt = false;
    for _ in 0..40 {
        wait(&mut game, 0.25, &[foe]);
        was_hurt |= game.health(foe) < max;
    }
    assert!(was_hurt);
}

/// One at a time, in the hands of a wounded copy next to its foe.
#[test]
fn every_spell_of_the_players_can_be_stolen() {
    let mut spells: Vec<SpellId> = Vec::new();
    for item in ItemId::ALL {
        let is_worn = matches!(
            item.def().slot,
            Some(
                catalog::Slot::Weapon
                    | catalog::Slot::Helmet
                    | catalog::Slot::Armor
                    | catalog::Slot::Shoes
            )
        );
        for spell in item.def().all_spells().filter(|_| is_worn) {
            if !spells.contains(&spell) {
                spells.push(spell);
            }
        }
    }
    let mut game = Game::new();
    let home = common::START + Vec2::X * 60.0;
    let foe = game.guest(7, home);
    let mut unused = Vec::new();
    for spell in spells {
        game.place(foe, home + Vec2::X * 1.2);
        game.set(foe, Statuses::default());
        let max = game.get::<Health>(foe).max;
        game.set_health(foe, max);
        let copy = game.dummy(ActorKind::Reflection, home);
        game.set(copy, Minion::new(None, home));
        let tactics = Tactics {
            spells: Some(vec![spell]),
            ..default()
        };
        game.set(copy, tactics);
        let whole = game.health(copy);
        game.set_health(copy, whole * 0.5);
        let mut was_cast = false;
        for _ in 0..20 {
            game.seconds(0.1);
            was_cast = !game.get::<Cooldowns>(copy).is_ready(spell);
            if was_cast {
                break;
            }
        }
        if !was_cast {
            unused.push(spell);
        }
        // Whoever goes away takes the rest of the spell along.
        game.seconds(0.5);
        game.app.world_mut().entity_mut(copy).despawn();
        game.steps(2);
        assert!(game.get::<Position>(foe).0.is_finite());
    }
    assert!(unused.is_empty(), "never cast: {unused:?}");
}

#[test]
fn it_leaves_concentration_to_its_owner() {
    let (mut game, boss) = ballroom();
    let foe = dancer(&mut game, 7, Vec2::X * 3.0);
    let helmet = Place::Equipped(catalog::Slot::Helmet);
    let chosen = SpellId::Concentration;
    game.inventory(foe).choose_spell(helmet, chosen);
    assert!(game.inventory(foe).knows(chosen, false));
    wait(&mut game, FIRST_THEFT, &[foe]);
    assert!(game.has::<Guise>(boss));
    let spells = game.get::<Tactics>(boss).spells.unwrap();
    assert!(!spells.contains(&chosen));
    // All the others, and its own.
    assert_eq!(spells.len(), 6);
}

#[test]
fn half_dead_it_steals_two_faces_and_both_go_away() {
    let (mut game, boss) = ballroom();
    let foe = dancer(&mut game, 7, Vec2::X * 3.0);
    let other = dancer(&mut game, 8, Vec2::Y * 3.0);
    game.steps(2);
    let max = game.get::<Health>(boss).max;
    game.set_health(boss, max * 0.4);
    let mut copy = None;
    for _ in 0..48 {
        wait(&mut game, 0.25, &[foe, other]);
        let world = game.app.world_mut();
        let mut copies = world.query_filtered::<(Entity, &Guise), With<Fleeting>>();
        copy = copies
            .iter(world)
            .next()
            .map(|(copy, guise)| (copy, guise.0.clone()));
        if copy.is_some() {
            break;
        }
    }
    let (copy, name) = copy.expect("a second face");
    assert_ne!(name, game.get::<Guise>(boss).0);

    // Everybody leaves: it starts over, alone and with its own face.
    for person in [foe, other] {
        game.place(person, common::START);
        let world = game.app.world_mut();
        world.entity_mut(person).remove::<Inside>();
    }
    game.steps(3);
    assert!(game.app.world().get_entity(copy).is_err());
    assert!(game.has::<Shielded>(boss) && !game.has::<Guise>(boss));
    assert!(!game.has::<Channeling>(boss));
    assert_eq!(game.health(boss), max);
    assert!(game.get::<Position>(boss).0.is_finite());
}
