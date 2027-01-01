//! The safe zone: who is in the city can neither hurt nor be hurt.

mod common;

use bevy::prelude::*;
use common::{ARENA, Game, START};
use drago_rules::{
    actors::{ActorKind, Position, enemies::Minion, player::PlayerCommand},
    battle::Team,
    combat::{
        attack::AutoAttack,
        cast::Casting,
        damage::{Health, Shielded},
        definition::{Dose, EffectKind},
        fight::InCombat,
        mana::Mana,
        spells::{SpellId, StatusId},
        status::Statuses,
    },
    config::{BASE_RADIUS, CITY_RADIUS},
    items::catalog::{ItemId, Source},
    mounts::Riding,
    social::SocialCommand,
    world::{
        grid::{Camp, Map, tile_of},
        island::ISLAND,
    },
};

/// Tiles from the border of the city, on the two sides of it.
const INSIDE: f32 = -1.0;
const OUTSIDE: f32 = 1.0;

/// A blow, a stab, something that flies and a push.
const BLOWS: [SpellId; 4] = [
    SpellId::Slash,
    SpellId::Thrust,
    SpellId::Fireball,
    SpellId::Gale,
];

/// An effect without damage.
fn slow() -> EffectKind {
    EffectKind::Apply(Dose::new(StatusId::Hampered.def()))
}

/// A spot in front of the east gate, some tiles after the border of the city.
fn beyond(tiles: f32) -> Vec2 {
    START + Vec2::X * (CITY_RADIUS + tiles)
}

/// Two people who are not friends, at these distances from the border.
fn rivals(one: f32, other: f32) -> (Game, Entity, Entity) {
    let mut game = Game::with_city();
    let one = game.guest(1, beyond(one));
    let other = game.guest(2, beyond(other));
    game.steps(2);
    (game, one, other)
}

/// Two people of the same party.
fn friends(one: f32, other: f32) -> (Game, Entity, Entity) {
    let (mut game, one, other) = rivals(one, other);
    let name = "Ospite 2".to_owned();
    game.ask(one, SocialCommand::Invite { name });
    game.steps(1);
    game.ask(other, SocialCommand::Answer { accepts: true });
    game.steps(1);
    (game, one, other)
}

fn at(game: &Game, who: Entity) -> Vec2 {
    game.get::<Position>(who).0
}

fn strike(game: &mut Game, author: Entity, target: Entity, spell: SpellId) {
    let point = at(game, target);
    game.cast(author, spell, point, Some(target));
    game.seconds(1.0);
}

fn assert_untouched(game: &Game, who: Entity, context: &str) {
    assert_eq!(game.get::<Health>(who).fraction(), 1.0, "{context}");
    assert_eq!(game.get::<Statuses>(who).iter().count(), 0, "{context}");
    assert!(!game.has::<InCombat>(who), "{context}");
}

#[test]
fn the_shield_comes_and_goes_with_the_border() {
    let mut game = Game::with_city();
    let player = game.player();
    game.steps(1);
    assert!(game.has::<Shielded>(player), "not at the start");

    game.place(player, beyond(INSIDE));
    for (goal, is_safe) in [(2.0, false), (-2.0, true)] {
        game.command(PlayerCommand::MoveTo(beyond(goal)));
        game.seconds(2.0);
        assert!(at(&game, player).distance(beyond(goal)) < 0.4);
        assert_eq!(game.has::<Shielded>(player), is_safe, "{goal}");
    }
}

#[test]
fn who_waits_for_a_battle_is_safe_everywhere() {
    for (place, is_safe) in [(INSIDE, true), (OUTSIDE, false)] {
        let mut game = Game::with_city();
        let person = game.guest(1, beyond(place));
        game.steps(2);
        game.ask(person, SocialCommand::JoinBattle);
        game.steps(5);
        assert!(game.has::<Shielded>(person), "waiting at {place}");
        game.ask(person, SocialCommand::LeaveBattle);
        game.steps(3);
        assert_eq!(game.has::<Shielded>(person), is_safe, "back at {place}");
    }
}

#[test]
fn without_a_city_nobody_touches_the_shields() {
    let mut game = Game::new();
    let player = game.player();
    assert!(!game.has::<Shielded>(player));
    game.set(player, Shielded);
    game.steps(3);
    assert!(game.has::<Shielded>(player));
}

#[test]
fn no_blow_crosses_the_border() {
    for (author, target) in [(OUTSIDE, INSIDE), (INSIDE, OUTSIDE), (INSIDE - 2.0, INSIDE)] {
        let (mut game, author, target) = rivals(author, target);
        let before = at(&game, target);
        for spell in BLOWS {
            strike(&mut game, author, target, spell);
            assert_untouched(&game, target, &format!("{spell:?} on {before}"));
            assert_eq!(at(&game, target), before, "{spell:?}");
        }
        game.affect(author, target, slow());
        game.steps(2);
        assert_untouched(&game, target, &format!("a slow on {before}"));
        assert!(!game.has::<InCombat>(author));
    }
}

#[test]
fn the_same_blows_work_outside() {
    for spell in BLOWS {
        let (mut game, author, target) = rivals(OUTSIDE, OUTSIDE + 2.0);
        strike(&mut game, author, target, spell);
        assert!(game.has::<InCombat>(target), "{spell:?}");
    }
    let (mut game, author, target) = rivals(OUTSIDE, OUTSIDE + 2.0);
    game.affect(author, target, slow());
    game.steps(2);
    assert!(game.has::<InCombat>(target));
    assert!(game.has_status(target, StatusId::Hampered.def()));
}

#[test]
fn from_the_city_spells_start_but_hurt_nobody() {
    let (mut game, author, guest) = rivals(INSIDE, OUTSIDE);
    let goblin = game.dummy(ActorKind::Goblin, beyond(OUTSIDE) + Vec2::Y * 0.5);
    game.cast(author, SpellId::Stomp, START, None);
    game.steps(2);
    assert!(game.has::<Casting>(author));
    game.seconds(1.0);

    // The weapon does not even start.
    for target in [guest, goblin] {
        game.command_from(author, PlayerCommand::Attack(target));
        game.seconds(1.5);
        assert_eq!(game.get::<AutoAttack>(author).target, Some(target));
        assert_untouched(&game, target, "attacked from the city");
    }
}

#[test]
fn the_animal_is_as_safe_as_its_rider() {
    for (rider, is_safe) in [(INSIDE, true), (OUTSIDE + 2.0, false)] {
        let (mut game, author, rider) = rivals(OUTSIDE, rider);
        let riding = Riding {
            animal: ItemId::Horse,
            health: Health::full(300.0),
        };
        game.set(rider, riding);
        strike(&mut game, author, rider, SpellId::Slash);
        let left = game.get::<Riding>(rider).health.fraction();
        assert_eq!(left == 1.0, is_safe, "{left}");
        assert_eq!(game.get::<Health>(rider).fraction(), 1.0);
    }
}

#[test]
fn who_strikes_counts_where_they_are_when_the_blow_lands() {
    for (from, to, hurts) in [(OUTSIDE, INSIDE, false), (INSIDE, OUTSIDE, true)] {
        let (mut game, author, target) = rivals(from, 5.0);
        game.cast(author, SpellId::SkyArrow, beyond(5.0), None);
        // The arrow has left and is still in the sky.
        game.seconds(0.5);
        assert!(!game.has::<Casting>(author));
        assert!(!game.has::<InCombat>(target));
        game.place(author, beyond(to));
        game.seconds(1.0);
        assert_eq!(game.has::<InCombat>(target), hurts, "from {from} to {to}");
    }
}

#[test]
fn who_is_struck_counts_where_they_are_when_the_blow_lands() {
    for (from, to, hurts) in [(OUTSIDE, INSIDE, false), (INSIDE, OUTSIDE, true)] {
        let (mut game, author, target) = rivals(OUTSIDE + 7.0, from);
        game.cast(author, SpellId::Fireball, beyond(from), None);
        // The ball is half way.
        game.seconds(0.5);
        assert!(!game.has::<InCombat>(target));
        game.place(target, beyond(to));
        game.seconds(1.0);
        assert_eq!(game.has::<InCombat>(target), hurts, "from {from} to {to}");
    }
}

#[test]
fn fire_stops_burning_across_the_border() {
    for (target, author, hurts) in [
        (INSIDE, OUTSIDE, false),
        (OUTSIDE, INSIDE, false),
        (OUTSIDE, OUTSIDE + 2.0, true),
    ] {
        let (mut game, target, author) = rivals(target, author);
        game.give(target, author, Dose::new(StatusId::Burning.def()), 1);
        game.seconds(2.5);
        assert_eq!(game.has::<InCombat>(target), hurts, "{target}");
        assert_eq!(game.get::<Health>(target).fraction() < 1.0, hurts);
    }
}

#[test]
fn healing_does_not_leave_the_city() {
    for (healer, friend, works) in [
        (INSIDE - 2.0, INSIDE, true),
        (INSIDE, OUTSIDE, false),
        (OUTSIDE, INSIDE, true),
        (OUTSIDE, OUTSIDE + 2.0, true),
    ] {
        let context = format!("from {healer} to {friend}");
        let (mut game, healer, friend) = friends(healer, friend);
        game.set_health(friend, 500.0);
        // Nothing comes back on its own.
        game.set(friend, InCombat::default());
        strike(&mut game, healer, friend, SpellId::HolyTouch);
        assert_eq!(game.health(friend) > 500.0, works, "{context}");
    }
}

#[test]
fn no_other_help_leaves_the_city() {
    let (mut game, helper, friend) = friends(INSIDE, OUTSIDE);
    let empty = Mana {
        current: 0.0,
        max: 200.0,
    };
    game.set(friend, empty);
    let (buff, debuff) = (StatusId::Rushing.def(), StatusId::Burning.def());
    game.apply(friend, debuff);
    let help = |game: &mut Game| {
        for effect in [
            EffectKind::RestoreMana(50.0),
            EffectKind::Cleanse,
            EffectKind::Apply(Dose::new(buff)),
        ] {
            game.affect(helper, friend, effect);
        }
    };
    help(&mut game);
    assert_eq!(game.get::<Mana>(friend), empty);
    assert!(game.has_status(friend, debuff) && !game.has_status(friend, buff));

    // Once both are inside everything works.
    game.place(friend, beyond(INSIDE - 1.0));
    help(&mut game);
    assert_eq!(game.get::<Mana>(friend).current, 50.0);
    assert!(!game.has_status(friend, debuff) && game.has_status(friend, buff));
}

#[test]
fn healing_over_time_goes_on_outside() {
    let (mut game, helper, friend) = friends(INSIDE - 2.0, INSIDE);
    // No status heals over time now, and only those of the game ever tick: this
    // is one that ticks, with healing in place of its damage.
    let healing = Dose::new(StatusId::Burning.def())
        .dealing(0.0)
        .healing(25.0);
    game.affect(helper, friend, EffectKind::Apply(healing));
    game.place(friend, beyond(OUTSIDE));
    game.set_health(friend, 500.0);
    game.set(friend, InCombat::default());
    game.seconds(2.5);
    assert!(!game.has::<Shielded>(friend));
    assert!(game.health(friend) > 500.0);
}

/// A goblin that lives a few steps from the city, and the only player.
fn camp() -> (Game, Entity, Entity) {
    let mut map = Map::open_with_city(START, ARENA);
    map.camps.push(Camp {
        position: beyond(7.0),
        members: vec![ActorKind::Goblin],
    });
    let mut game = Game::on(map);
    let world = game.app.world_mut();
    let enemy = world
        .query_filtered::<Entity, With<Minion>>()
        .single(world)
        .unwrap();
    let player = game.player();
    (game, enemy, player)
}

#[test]
fn an_enemy_turns_back_at_the_border() {
    let (mut game, enemy, player) = camp();
    game.place(player, beyond(2.0));
    game.seconds(0.5);
    assert_eq!(game.get::<AutoAttack>(enemy).target, Some(player));
    assert!(
        at(&game, enemy).x < beyond(7.0).x - 0.5,
        "it does not chase"
    );

    game.place(player, beyond(-0.5));
    for _ in 0..300 {
        game.steps(1);
        assert!(at(&game, enemy).distance(START) > CITY_RADIUS);
    }
    assert_eq!(game.get::<AutoAttack>(enemy).target, None);
    assert!(at(&game, enemy).distance(beyond(7.0)) < 0.5);
    assert_untouched(&game, player, "in the city");
}

#[test]
fn an_enemy_does_not_cross_the_city_after_someone_outside() {
    let (mut game, enemy, player) = camp();
    game.place(player, beyond(3.0));
    game.place(enemy, beyond(-0.1));
    game.steps(2);
    let world = game.app.world();
    assert!(world.get::<Minion>(enemy).unwrap().is_returning);
    assert_eq!(game.get::<AutoAttack>(enemy).target, None);
    game.seconds(1.0);
    assert!(at(&game, enemy).distance(START) > CITY_RADIUS);
}

#[test]
fn the_dragon_keeps_its_own_shield() {
    let mut game = Game::with_city();
    let (player, dragon) = (game.player(), game.dragon());
    assert!(game.has::<Shielded>(dragon));
    game.place(player, ARENA.center + Vec2::X * 4.0);
    game.steps(3);
    assert!(!game.has::<Shielded>(dragon) && !game.has::<Shielded>(player));
    game.place(player, START);
    game.steps(3);
    assert!(game.has::<Shielded>(dragon) && game.has::<Shielded>(player));
}

#[test]
fn the_bases_keep_their_rules() {
    let (mut game, helper, friend) = rivals(INSIDE, OUTSIDE);
    let base = Team::Blue.base();
    let way = (ISLAND.center - base).normalize();
    for player in [helper, friend] {
        game.set(player, Team::Blue);
    }
    game.place(helper, base);
    game.place(friend, base + way * (BASE_RADIUS + 1.0));
    let foe = game.dummy(ActorKind::Goblin, base + way * (BASE_RADIUS + 3.0));
    game.steps(3);
    assert!(game.has::<Shielded>(helper) && !game.has::<Shielded>(friend));

    game.affect(helper, foe, EffectKind::Damage(50.0));
    assert_eq!(game.get::<Health>(foe).fraction(), 1.0);
    // Unlike the city, a base lets the help out.
    game.set_health(friend, 500.0);
    game.affect(helper, friend, EffectKind::Heal(32.0));
    assert!(game.health(friend) > 500.0);

    // Who is in a battle has nothing from the city.
    game.place(friend, START);
    for _ in 0..3 {
        game.steps(1);
        assert!(!game.has::<Shielded>(friend));
    }
}

#[test]
fn there_is_something_to_gather_outside_the_gate() {
    let map = Map::open_with_city(START, ARENA);
    let reach = CITY_RADIUS as i32;
    let tiles = (-reach..=reach).flat_map(|y| (-reach..=reach).map(move |x| IVec2::new(x, y)));
    let veins: Vec<_> = tiles
        .filter_map(|offset| map.vein(tile_of(START) + offset))
        .collect();
    assert!(veins.iter().all(|vein| vein.tier == 1));
    for source in Source::ALL {
        let count = veins.iter().filter(|vein| vein.source == source).count();
        assert_eq!(count, 5, "{source:?}");
    }
}
