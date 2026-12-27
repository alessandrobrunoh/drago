//! Spells of cloth and leather.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{
        cast::Channeling,
        damage::Health,
        definition::School,
        mana::Mana,
        spells::{SpellId, StatusId},
        stats::{Sheet, Stat},
        status::{Given, Statuses},
    },
};

/// Far from the player, who has nothing to do with these tests.
const FIELD: Vec2 = Vec2::new(START.x + 30.0, START.y);

fn goblin(game: &mut Game, away: f32) -> Entity {
    game.dummy(ActorKind::Goblin, FIELD + Vec2::X * away)
}

fn person(game: &mut Game, away: f32) -> Entity {
    game.dummy(ActorKind::Player, FIELD + Vec2::X * away)
}

fn healing(game: &Game, who: Entity) -> f32 {
    game.get::<Sheet>(who).0.healing
}

fn multiplier(game: &Game, who: Entity, stat: Stat) -> f32 {
    game.get::<Statuses>(who).multiplier(stat)
}

fn assert_near(value: f32, expected: f32) {
    assert!(
        (value - expected).abs() < 0.01,
        "{value} instead of {expected}"
    );
}

#[test]
fn the_thread_of_life_finds_the_most_wounded() {
    let mut game = Game::new();
    let caster = goblin(&mut game, 0.0);
    let near = goblin(&mut game, 2.0);
    let worst = goblin(&mut game, 6.0);
    let far = goblin(&mut game, 14.0);
    for (who, health) in [(near, 200.0), (worst, 100.0), (far, 10.0)] {
        game.set_health(who, health);
    }
    game.cast(caster, SpellId::LifeThread, FIELD, None);
    game.steps(3);
    let healing = healing(&game, caster);
    assert_near(game.health(near), 200.0 + 8.0 * healing);
    assert_near(game.health(worst), 100.0 + 98.0 * healing);
    assert_near(game.health(far), 10.0);
}

#[test]
fn cold_blood_hastens_the_healthy_and_heals_the_wounded() {
    for (health, healed, is_thrilled) in [(400.0, 15.0, true), (100.0, 105.0, false)] {
        let mut game = Game::new();
        let caster = goblin(&mut game, 0.0);
        game.set(caster, Health::full(600.0));
        game.set_health(caster, health);
        game.cast(caster, SpellId::ColdBlood, FIELD, None);
        game.steps(3);
        let healing = healing(&game, caster);
        assert_near(game.health(caster), health + healed * healing);
        assert_eq!(
            game.has_status(caster, StatusId::Thrilled.def()),
            is_thrilled
        );
    }
}

#[test]
fn a_patch_closes_more_of_a_larger_wound() {
    for (health, healed) in [(300.0, 105.0), (60.0, 153.0)] {
        let mut game = Game::new();
        let caster = goblin(&mut game, 0.0);
        game.set(caster, Health::full(600.0));
        game.set_health(caster, health);
        game.cast(caster, SpellId::PatchUp, FIELD, None);
        game.steps(3);
        let healing = healing(&game, caster);
        assert_near(game.health(caster), health + healed * healing);
    }
}

#[test]
fn the_trail_lasts_when_a_wounded_enemy_is_near() {
    for (health, away, is_long) in [
        (600.0, 8.0, false),
        (100.0, 8.0, true),
        (100.0, 20.0, false),
    ] {
        let mut game = Game::new();
        let caster = person(&mut game, 0.0);
        let prey = goblin(&mut game, away);
        game.set(prey, Health::full(600.0));
        game.set_health(prey, health);
        game.cast(caster, SpellId::OnTheTrail, FIELD, None);
        game.steps(3);
        let hasted = StatusId::Hasted.def();
        assert!(game.has_status(caster, hasted));
        game.seconds(2.5);
        assert_eq!(game.has_status(caster, hasted), is_long, "{health} {away}");
        game.seconds(4.0);
        assert!(!game.has_status(caster, hasted));
    }
}

#[test]
fn a_kindled_mind_hurts_and_heals_more() {
    let mut game = Game::new();
    let caster = person(&mut game, 0.0);
    game.cast(caster, SpellId::KindledMind, FIELD, None);
    game.steps(3);
    assert_near(multiplier(&game, caster, Stat::Damage), 1.2);
    assert_near(multiplier(&game, caster, Stat::Healing), 1.2);
    game.seconds(6.1);
    assert!(!game.has_status(caster, StatusId::Kindled.def()));
}

#[test]
fn purify_leaves_a_moment_without_control() {
    let mut game = Game::new();
    let caster = person(&mut game, 0.0);
    game.apply(caster, StatusId::Rooted.def());
    game.apply(caster, StatusId::Chilled.def());
    game.cast(caster, SpellId::Purify, FIELD, None);
    game.steps(3);
    assert!(!game.has_status(caster, StatusId::Rooted.def()));
    assert!(!game.has_status(caster, StatusId::Chilled.def()));
    assert!(game.has_status(caster, StatusId::Lucid.def()));
    for control in [StatusId::Stunned, StatusId::Rooted, StatusId::Silenced] {
        assert_eq!(game.apply(caster, control.def()), Given::Refused);
    }
    // A slow is not a control.
    assert_eq!(game.apply(caster, StatusId::Chilled.def()), Given::Added);
    game.seconds(1.6);
    assert_eq!(game.apply(caster, StatusId::Stunned.def()), Given::Added);
}

#[test]
fn a_whistle_makes_a_friend_forget_the_slows() {
    let mut game = Game::new();
    let caster = goblin(&mut game, 0.0);
    let ally = goblin(&mut game, 8.0);
    game.apply(ally, StatusId::Chilled.def());
    assert!(multiplier(&game, ally, Stat::Speed) < 1.0);
    game.cast(caster, SpellId::Whistle, FIELD, Some(ally));
    game.steps(3);
    assert!(game.has_status(ally, StatusId::Called.def()));
    assert_near(multiplier(&game, ally, Stat::Speed), 1.6);
    assert!(!game.has_status(caster, StatusId::Hasted.def()));
}

#[test]
fn the_chrysalis_protects_until_its_owner_walks_away() {
    let mut game = Game::new();
    let player = game.player();
    game.set_health(player, 500.0);
    game.cast(player, SpellId::Chrysalis, START, None);
    game.seconds(1.2);
    assert!(game.has::<Channeling>(player));
    assert_near(game.get::<Statuses>(player).taken_multiplier(), 0.25);
    assert!(game.health(player) > 500.0 + 3.0 * 21.0 - 0.01);
    game.command(PlayerCommand::MoveTo(START + Vec2::X * 5.0));
    game.seconds(0.9);
    assert!(!game.has::<Channeling>(player));
    assert!(!game.has_status(player, StatusId::Enclosed.def()));
    assert!(game.get::<Position>(player).0.x > START.x);
}

#[test]
fn the_rune_lining_stops_magic_and_gives_mana_back() {
    let mut game = Game::new();
    let caster = person(&mut game, 0.0);
    let mut sheet = game.get::<Sheet>(caster);
    sheet.0.mana_regen = 0.0;
    game.set(caster, sheet);
    game.set(
        caster,
        Mana {
            current: 20.0,
            max: 200.0,
        },
    );
    game.cast(caster, SpellId::RuneLining, FIELD, None);
    game.steps(3);
    let statuses = game.get::<Statuses>(caster);
    assert_near(statuses.defence_multiplier(School::Magic), 1.8);
    assert_near(statuses.defence_multiplier(School::Physical), 1.0);
    assert_near(game.get::<Mana>(caster).current, 10.0);
    game.seconds(4.1);
    assert_near(game.get::<Mana>(caster).current, 58.0);
    assert!(!game.has_status(caster, StatusId::Runic.def()));
}

#[test]
fn smoke_and_dew_follow_who_carries_them() {
    let mut game = Game::new();
    let caster = goblin(&mut game, 0.0);
    let ally = goblin(&mut game, 11.0);
    let enemy = person(&mut game, 12.0);
    game.set_health(ally, 100.0);
    game.cast(caster, SpellId::SmokeScreen, FIELD, None);
    game.cast(caster, SpellId::DewTrail, FIELD, None);
    game.seconds(1.2);
    assert!(!game.has_status(enemy, StatusId::Blinded.def()));
    assert_near(game.health(ally), 100.0);
    game.place(caster, FIELD + Vec2::X * 10.0);
    game.seconds(0.6);
    assert!(game.has_status(enemy, StatusId::Blinded.def()));
    assert!(game.health(ally) > 100.0);
}
