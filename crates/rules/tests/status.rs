//! Buffs, debuffs, stuns and cleanse.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{
        damage::damage_amount,
        definition::StatusDef,
        spells::{SpellId, StatusId},
        status::Statuses,
    },
};

const fn change(name: &'static str, dealt: f32, taken: f32) -> StatusDef {
    StatusDef {
        name,
        is_debuff: false,
        duration: 5.0,
        dealt,
        taken,
        speed: 0.0,
        stun: false,
    }
}

static HARDER: StatusDef = change("harder", 0.0, -0.4);
static HARDEST: StatusDef = change("hardest", 0.0, -0.9);
static WEAKER: StatusDef = change("weaker", 0.0, 0.2);
static STRONGER: StatusDef = change("stronger", 0.25, 0.0);
static HUGE: StatusDef = change("huge", 9.0, 0.0);

fn with(defs: &[&'static StatusDef]) -> Statuses {
    let mut statuses = Statuses::default();
    for def in defs {
        statuses.apply(def);
    }
    statuses
}

#[test]
fn changes_to_damage_add_up_and_have_limits() {
    let plain = with(&[]);
    let amount = |caster: &Statuses, target: &Statuses| damage_amount(100.0, 1.2, caster, target);
    let close = |a: f32, b: f32| assert!((a - b).abs() < 0.01, "{a} {b}");

    close(amount(&plain, &plain), 120.0);
    close(
        amount(&with(&[&STRONGER]), &with(&[&WEAKER])),
        120.0 * 1.25 * 1.2,
    );
    close(amount(&plain, &with(&[&HARDER, &WEAKER])), 120.0 * 0.8);
    // Nobody becomes invulnerable, and nobody deals endless damage.
    close(amount(&plain, &with(&[&HARDER, &HARDEST])), 120.0 * 0.25);
    close(amount(&with(&[&HUGE]), &plain), 120.0 * 3.0);
}

#[test]
fn the_same_status_restarts_without_adding_up() {
    let mut statuses = with(&[&WEAKER]);
    statuses.tick(4.0);
    statuses.apply(&WEAKER);
    assert_eq!(statuses.iter().count(), 1);
    statuses.tick(4.0);
    assert_eq!(statuses.iter().count(), 1);
    statuses.tick(1.1);
    assert_eq!(statuses.iter().count(), 0);
}

#[test]
fn cleanse_removes_debuffs_and_keeps_buffs() {
    let mut game = Game::new();
    let player = game.player();
    let shaman = game.dummy(ActorKind::Shaman, START + Vec2::X * 4.0);

    game.cast(player, SpellId::WarCry, START, None);
    game.seconds(0.6);
    game.cast(shaman, SpellId::Curse, START, Some(player));
    game.seconds(0.7);
    assert!(game.has_status(player, StatusId::Cursed.def()));
    assert!(game.get::<Statuses>(player).taken_multiplier() > 1.0);

    game.cast(player, SpellId::Purify, START, None);
    game.seconds(0.7);
    let statuses = game.get::<Statuses>(player);
    assert!(!game.has_status(player, StatusId::Cursed.def()));
    assert_eq!(statuses.taken_multiplier(), 1.0);
    assert!(statuses.dealt_multiplier() > 1.0, "the buff is still there");
}

#[test]
fn a_stunned_character_neither_walks_nor_casts() {
    let mut game = Game::new();
    let player = game.player();
    game.apply(player, StatusId::Stunned.def());
    game.command(PlayerCommand::MoveTo(START + Vec2::X * 5.0));
    game.cast(player, SpellId::Purify, START, None);
    game.seconds(0.6);
    assert_eq!(game.get::<Position>(player).0, START);
    assert!(
        game.has_status(player, StatusId::Stunned.def()),
        "no cleanse either"
    );
}

#[test]
fn a_stun_is_followed_by_immunity() {
    let mut statuses = Statuses::default();
    assert!(statuses.apply(StatusId::Stunned.def()));
    assert!(!statuses.apply(StatusId::Knocked.def()), "already stunned");
    statuses.tick(StatusId::Stunned.def().duration + 0.01);
    assert!(!statuses.is_stunned());
    assert!(!statuses.apply(StatusId::Stunned.def()));
    statuses.tick(2.9);
    assert!(!statuses.apply(StatusId::Stunned.def()));
    statuses.tick(0.2);
    assert!(statuses.apply(StatusId::Stunned.def()));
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
    assert!(
        (normal - 4.4).abs() < 0.2,
        "4 tiles per second, +10% from boots"
    );
    assert!(walked(Some(StatusId::Hasted.def())) > normal * 1.5);
    assert!(walked(Some(StatusId::Chilled.def())) < normal * 0.7);
}
