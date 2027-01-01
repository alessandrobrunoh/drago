//! Whole battles without a window: they end, they can be played again step by
//! step, and each side has who it needs.

use bevy::prelude::*;
use drago_clash::{
    Clash,
    army::Army,
    battle::Hero,
    field::clearing,
    headless,
    roster::{ROLES, Role, chosen, parties},
    tally::{LIMIT, Tally},
};
use drago_rules::{
    actors::Position,
    battle::Team,
    combat::spells::SpellId,
    config::TICKS_PER_SECOND,
    items::catalog::{ItemId, Rune},
};

fn battle(clash: Clash) -> App {
    let (map, field) = clearing();
    let mut app = headless::app(map, field, clash.seed);
    headless::begin(&mut app, clash);
    app
}

/// Up to the end: who won and when.
fn fight(app: &mut App) -> (Option<Team>, f32) {
    let most = ((LIMIT + 5.0) * TICKS_PER_SECOND as f32) as u32;
    for _ in 0..most {
        app.update();
        if let Some(over) = app.world().resource::<Tally>().over {
            return over;
        }
    }
    panic!("the battle never ends");
}

/// How many of each role a side has.
fn roles(app: &App, side: Team) -> [usize; ROLES] {
    let mut count = [0; ROLES];
    let minds = &app.world().resource::<Army>().minds;
    for mind in minds.iter().filter(|mind| mind.side == side) {
        count[mind.role() as usize] += 1;
    }
    count
}

#[test]
fn a_party_against_a_party_ends() {
    let mut app = battle(Clash::new(5, 1));
    fight(&mut app);
    let tally = app.world().resource::<Tally>();
    assert!(tally.stats.iter().any(|stat| stat.damage > 0.0));
}

#[test]
fn twenty_against_twenty_ends_with_the_work_of_every_role() {
    let mut app = battle(Clash::new(20, 1));
    fight(&mut app);
    let world = app.world();
    let (army, tally) = (world.resource::<Army>(), world.resource::<Tally>());
    let sum = |role: Role, of: fn(&drago_clash::tally::Stat) -> f32| -> f32 {
        let fighters = army.minds.iter().zip(&tally.stats);
        fighters
            .filter(|(mind, _)| mind.role() == role)
            .map(|(_, stat)| of(stat))
            .sum()
    };
    assert!(sum(Role::Melee, |stat| stat.damage) > 0.0);
    assert!(sum(Role::Ranged, |stat| stat.damage) > 0.0);
    assert!(sum(Role::Healer, |stat| stat.healing) > 0.0);
    assert!(sum(Role::Support, |stat| stat.shielding) > 0.0);
    let deaths: u32 = tally.stats.iter().map(|stat| stat.deaths).sum();
    assert_eq!(deaths, tally.deaths[0] + tally.deaths[1]);
}

#[test]
fn the_same_seed_gives_the_same_battle() {
    let play = || {
        let mut app = battle(Clash::new(5, 7));
        let over = fight(&mut app);
        let world = app.world();
        let places: Vec<Vec2> = world
            .resource::<Army>()
            .minds
            .iter()
            .filter_map(|mind| world.get::<Position>(mind.entity))
            .map(|position| position.0)
            .collect();
        (over, places)
    };
    assert_eq!(play(), play());
}

#[test]
fn each_side_has_the_right_roles() {
    // Tank, melee, ranged, healer, support.
    for (size, wanted) in [
        (5, [1, 1, 1, 1, 1]),
        (10, [3, 2, 2, 2, 1]),
        (20, [5, 4, 4, 4, 3]),
    ] {
        let app = battle(Clash::new(size, 1));
        for side in Team::ALL {
            assert_eq!(roles(&app, side), wanted, "{size} {side:?}");
        }
    }
}

#[test]
fn the_rune_follows_the_role() {
    for build in parties(20).into_iter().flatten() {
        let rune = match build.role {
            Role::Tank => Rune::Stone,
            Role::Melee | Role::Ranged => Rune::Fire,
            Role::Healer => Rune::Holy,
            Role::Support => Rune::Arcane,
        };
        assert_eq!(build.rune, rune);
    }
}

/// So that what nobody plays does not go unseen in the battles.
#[test]
fn a_twenty_carries_every_spell() {
    let carried: Vec<SpellId> = parties(20)
        .into_iter()
        .flatten()
        .flat_map(|build| build.keys())
        .collect();
    let gear = [
        ItemId::RunicSabre3,
        ItemId::RunicLongbow3,
        ItemId::RunicRod3,
        ItemId::PlateHelmet3,
        ItemId::PlateArmor3,
        ItemId::PlateBoots3,
    ];
    for item in gear {
        for spell in item.def().all_spells() {
            assert!(carried.contains(&spell), "{spell:?} of {item:?}");
        }
    }
}

#[test]
fn every_role_can_be_played_with_every_weapon() {
    for role in Role::ALL {
        for weapon in [
            ItemId::RunicSabre3,
            ItemId::RunicLongbow3,
            ItemId::RunicRod3,
        ] {
            let build = chosen(role, weapon);
            assert_eq!((build.role, build.weapon), (role, weapon));
            // Wearing it is what says whether the weapon gives those spells.
            let hero = Some(Hero { role, weapon });
            let app = battle(Clash {
                hero,
                ..Clash::new(5, 1)
            });
            let minds = &app.world().resource::<Army>().minds;
            let played: Vec<_> = minds.iter().filter(|mind| mind.is_played).collect();
            assert_eq!(played.len(), 1);
            assert_eq!((played[0].side, played[0].role()), (Team::Blue, role));
            assert_eq!(roles(&app, Team::Blue), roles(&app, Team::Red));
        }
    }
}
