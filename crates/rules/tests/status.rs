//! Status levels belong to the target, but keep the strength of each author.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{
        damage::Dead,
        definition::{Dose, EffectKind, StatusDef},
        spells::{SpellId, StatusId},
        stats::Stat,
        status::{Given, Statuses},
    },
};

#[test]
fn only_the_three_strongest_levels_tick() {
    let mut game = Game::new();
    let target = game.player();
    let burn = Dose::new(StatusId::Burning.def());
    let first = game.dummy(ActorKind::Goblin, START + Vec2::X);
    assert_eq!(game.give(target, first, burn, 1), Given::Added);
    assert_eq!(game.give(target, first, burn, 1), Given::Renewed);
    assert_eq!(game.get::<Statuses>(target).level_of(burn.def), 1);
    for damage in [12.0, 9.0, 15.0, 4.0] {
        let author = game.dummy(ActorKind::Goblin, START + Vec2::Y);
        game.give(target, author, burn.dealing(damage), 2);
    }
    let mut statuses = game.get::<Statuses>(target);
    assert_eq!(statuses.level_of(burn.def), 3);
    let ticks = statuses.tick(5.0);
    assert_eq!(ticks.len(), 12);
    for second in ticks.as_chunks::<3>().0 {
        assert_eq!(second.iter().map(|tick| tick.damage).sum::<f32>(), 36.0);
        assert!(second.iter().all(|tick| tick.author != first));
    }
    assert_eq!(statuses.level_of(burn.def), 0);
}

#[test]
fn a_renewal_extends_all_levels_without_another_initial_hit() {
    let mut game = Game::new();
    let author = game.player();
    let target = game.dummy(ActorKind::Goblin, START + Vec2::X);
    let burn = Dose::new(StatusId::Burning.def());
    let before = game.health(target);
    game.affect(author, target, EffectKind::Apply(burn));
    let after = game.health(target);
    assert!(after < before);
    game.affect(author, target, EffectKind::Apply(burn));
    assert_eq!(game.health(target), after);
    game.give(target, author, burn, 2);
    game.seconds(3.5);
    assert_eq!(game.give(target, author, burn, 2), Given::Renewed);
    game.seconds(1.0);
    assert_eq!(game.get::<Statuses>(target).level_of(burn.def), 2);
}

static FIXED_BUFF: StatusDef = StatusDef {
    cleansable: false,
    ..*StatusId::Rushing.def()
};
static FIXED_DEBUFF: StatusDef = StatusDef {
    cleansable: false,
    ..*StatusId::Hampered.def()
};
static WOUND: StatusDef = StatusDef {
    immunity: 6.0,
    ..*StatusId::Wounded.def()
};

#[test]
fn cleanse_and_purge_leave_protected_effects_and_start_immunity() {
    let mut game = Game::new();
    let who = game.player();
    for def in [&FIXED_BUFF, &FIXED_DEBUFF, &WOUND, StatusId::Furious.def()] {
        game.apply(who, def);
    }
    game.affect(who, who, EffectKind::Cleanse);
    assert!(!game.has_status(who, &WOUND));
    assert!(game.get::<Statuses>(who).multiplier(Stat::Damage) > 1.0);
    assert_eq!(game.apply(who, &WOUND), Given::Refused);
    game.affect(who, who, EffectKind::Purge);
    assert!(!game.has_status(who, StatusId::Furious.def()));
    assert!(game.has_status(who, &FIXED_BUFF));
    assert!(game.has_status(who, &FIXED_DEBUFF));
    game.seconds(6.0);
    assert_eq!(game.apply(who, &WOUND), Given::Added);
    game.seconds(f64::from(WOUND.duration));
    assert_eq!(game.apply(who, &WOUND), Given::Refused);
}

#[test]
fn what_persists_stays_after_a_purge_and_a_death() {
    let mut game = Game::new();
    let who = game.player();
    let (renowned, rushing) = (StatusId::Renowned.def(), StatusId::Rushing.def());
    game.apply(who, renowned);
    game.apply(who, rushing);
    game.affect(who, who, EffectKind::Purge);
    assert!(game.has_status(who, renowned) && !game.has_status(who, rushing));

    game.apply(who, rushing);
    // As when another player does it: a monster only knocks out.
    game.set_health(who, 0.0);
    game.set(who, Dead);
    game.steps(3);
    assert!(game.has::<Dead>(who));
    game.respawn(who);
    game.steps(2);
    assert!(!game.has::<Dead>(who));
    assert!(game.has_status(who, renowned) && !game.has_status(who, rushing));
    let statuses = game.get::<Statuses>(who);
    let (_, left) = statuses.lasting().next().expect("it is there");
    assert!((3590.0..3600.0).contains(&left), "{left}");
}

#[test]
fn only_what_persists_comes_back_from_a_save() {
    let mut statuses = Statuses::default();
    for (status, seconds) in [
        (StatusId::Rushing, 5.0),
        (StatusId::Renowned, 0.0),
        (StatusId::Renowned, f32::NAN),
    ] {
        statuses.restore(status, seconds);
        assert_eq!(statuses.iter().count(), 0, "{status:?} {seconds}");
    }
    statuses.restore(StatusId::Renowned, 1e9);
    let lasting: Vec<_> = statuses.lasting().collect();
    assert_eq!(lasting, [(StatusId::Renowned, 3600.0)], "never more");
}

#[test]
fn a_stunned_character_neither_walks_nor_casts() {
    let mut game = Game::new();
    let player = game.player();
    game.apply(player, StatusId::Stunned.def());
    game.command(PlayerCommand::MoveTo(START + Vec2::X * 5.0));
    game.cast(player, SpellId::StoneSkin, START, None);
    game.seconds(0.6);
    assert_eq!(game.get::<Position>(player).0, START);
    assert!(game.has_status(player, StatusId::Stunned.def()));
}

/// Health lost by a player for one blow, with so many levels of the banner.
fn lost_near_banners(levels: u8, from_a_player: bool) -> f32 {
    let mut game = Game::new();
    let target = game.player();
    let author = if from_a_player {
        game.guest(1, START + Vec2::X)
    } else {
        game.dummy(ActorKind::Goblin, START + Vec2::X)
    };
    game.steps(2);
    let mut statuses = game.get::<Statuses>(target);
    statuses.set_levels(StatusId::Bannered.def(), levels, target);
    game.set(target, statuses);
    let before = game.health(target);
    game.hit(author, SpellId::Slash, &[target], 40.0);
    before - game.health(target)
}

#[test]
fn a_banner_softens_the_blows_of_players_only() {
    let bare = lost_near_banners(0, true);
    assert!(bare > 0.0);
    for levels in 1..=3 {
        let expected = bare * (1.0 - 0.05 * f32::from(levels));
        let lost = lost_near_banners(levels, true);
        assert!((lost - expected).abs() < 0.01, "{levels}: {lost}");
    }
    let enemy = lost_near_banners(0, false);
    assert!(enemy > 0.0);
    assert_eq!(lost_near_banners(3, false), enemy);
}

#[test]
fn a_banner_softens_the_wounds_left_by_a_player_who_has_died() {
    let ticked = |levels: u8| {
        let mut game = Game::new();
        let target = game.player();
        let author = game.guest(1, START + Vec2::X);
        game.steps(2);
        let burn = Dose::new(StatusId::Burning.def()).dealing(20.0);
        game.give(target, author, burn, 1);
        let mut statuses = game.get::<Statuses>(target);
        statuses.set_levels(StatusId::Bannered.def(), levels, target);
        game.set(target, statuses);
        game.slay(author);
        let before = game.health(target);
        game.seconds(1.1);
        before - game.health(target)
    };
    let (bare, covered) = (ticked(0), ticked(3));
    assert!(bare > 0.0);
    assert!(covered < bare * 0.9, "{covered} {bare}");
}

#[test]
fn banner_levels_stop_at_three_and_speed_up_the_attack() {
    let mut game = Game::new();
    let who = game.player();
    let def = StatusId::Bannered.def();
    let mut statuses = Statuses::default();
    let normal = statuses.multiplier(Stat::AttackSpeed);
    for (asked, got) in [(1, 1), (2, 2), (3, 3), (7, 3), (0, 0)] {
        statuses.set_levels(def, asked, who);
        assert_eq!(statuses.level_of(def), got);
        let faster = normal + 0.1 * f32::from(got);
        assert!((statuses.multiplier(Stat::AttackSpeed) - faster).abs() < 0.001);
    }
    assert!(!statuses.set_levels(def, 0, who), "nothing to change");
    statuses.set_levels(def, 2, who);
    assert!(!statuses.purge(), "only the banner takes it away");
}

#[test]
fn speed_changes_how_far_one_walks() {
    let walked = |status: Option<&'static StatusDef>| {
        let mut game = Game::new();
        let player = game.player();
        if let Some(status) = status {
            game.apply(player, status);
        }
        game.command(PlayerCommand::MoveTo(START + Vec2::X * 20.0));
        game.seconds(1.0);
        game.get::<Position>(player).0.distance(START)
    };
    let normal = walked(None);
    assert!((normal - 4.2).abs() < 0.2);
    for (status, share) in [(StatusId::Rushing, 1.8), (StatusId::Hampered, 0.7)] {
        let changed = walked(Some(status.def())) / normal;
        assert!((changed - share).abs() < 0.02, "{status:?}: {changed}");
    }
}
