mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::ActorKind,
    combat::{
        control::Freedom,
        definition::{Control, Dose, EffectKind, LONGEST_STUN},
        shove::{LONGEST_SHOVE, Shove},
        spells::StatusId,
        status::{Given, Statuses},
    },
};

#[test]
fn each_kind_has_its_own_memory() {
    let mut statuses = Statuses::default();
    let kinds = [
        Control::Stun,
        Control::Root,
        Control::Silence,
        Control::Shove,
    ];
    for share in [1.0, 0.5, 0.25] {
        for kind in kinds {
            assert_eq!(statuses.resist(kind, 0.25), Some(share));
        }
        statuses.tick(0.25 * share);
    }
    statuses.tick(14.99);
    for kind in kinds {
        assert_eq!(statuses.resist(kind, 0.25), None);
    }
    statuses.tick(0.01);
    for kind in kinds {
        assert_eq!(statuses.resist(kind, 0.25), Some(1.0));
    }
}

#[test]
fn overlapping_stuns_cannot_shorten_the_memory_but_cleanse_can() {
    let mut game = Game::new();
    let player = game.player();
    // From two casts: the blows of the same one count once.
    for (status, cast) in [(StatusId::Stunned, 1), (StatusId::Knocked, 2)] {
        game.give(player, player, Dose::new(status.def()), cast);
    }
    let mut statuses = game.get::<Statuses>(player);
    statuses.tick(16.0);
    assert_eq!(statuses.resist(Control::Stun, 1.0), Some(0.25));
    game.affect(player, player, EffectKind::Cleanse);
    let mut statuses = game.get::<Statuses>(player);
    statuses.tick(15.0);
    assert_eq!(statuses.resist(Control::Stun, 1.0), Some(1.0));
}

#[test]
fn ten_maces_share_less_than_four_seconds_of_block() {
    let mut game = Game::new();
    let target = game.player();
    let stun = Dose::new(StatusId::Stunned.def()).lasting(LONGEST_STUN);
    let mut blocked = 0.0;
    for cast in 1..=10 {
        let attacker = game.guest(cast, START + Vec2::X);
        let mut statuses = game.get::<Statuses>(target);
        if let Some(share) = statuses.resist(Control::Shove, LONGEST_SHOVE) {
            let seconds = share * LONGEST_SHOVE;
            blocked += seconds;
            statuses.tick(seconds);
        }
        game.set(target, statuses);
        if game.give(target, attacker, stun, cast as u32) == Given::Added {
            let mut statuses = game.get::<Statuses>(target);
            assert!(!Freedom::of(&statuses, None).attack);
            let seconds = statuses.iter().next().unwrap().remaining;
            blocked += seconds;
            statuses.tick(seconds);
            game.set(target, statuses);
        }
    }
    assert!((blocked - 3.675).abs() < 0.001);
    assert!(blocked < 4.0);
}

#[test]
fn the_dragon_ignores_control_and_only_enemies_can_be_taunted() {
    let mut game = Game::new();
    let player = game.player();
    let dragon = game.dummy(ActorKind::Dragon, START + Vec2::X);
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::Y);
    for id in [
        StatusId::Stunned,
        StatusId::Rooted,
        StatusId::Silenced,
        StatusId::Taunted,
    ] {
        assert_eq!(
            game.give(dragon, player, Dose::new(id.def()), 1),
            Given::Refused
        );
    }
    game.affect(player, dragon, EffectKind::Push(2.0));
    assert!(!game.has::<Shove>(dragon));
    let taunt = Dose::new(StatusId::Taunted.def());
    assert_eq!(game.give(player, goblin, taunt, 1), Given::Refused);
    assert_eq!(game.give(goblin, player, taunt, 1), Given::Added);
    assert_eq!(game.get::<Statuses>(goblin).taunted_by(), Some(player));
}
