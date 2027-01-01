//! Which orders and controls stop a spell, before and after release.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Position, player::PlayerCommand},
    combat::{
        cast::{ActiveSpell, Aim, Casting, Channeling, CombatEvent, Cooldowns, Standing, pace},
        mana::Mana,
        shove::Shove,
        spells::{SpellId, StatusId},
        status::Statuses,
    },
};

fn interrupted(game: &Game, who: Entity, which: SpellId) -> bool {
    let messages = game.resource::<Messages<CombatEvent>>();
    messages.get_cursor().read(messages).any(|event| {
        matches!(event, CombatEvent::Interrupted { caster, spell, .. } if *caster == who && *spell == which)
    })
}

#[test]
fn silence_interrupts_before_payment() {
    let mut game = Game::new();
    let player = game.player();
    let spell = SpellId::Meteor;
    let before = game.get::<Mana>(player);
    game.cast(player, spell, START, None);
    game.seconds(0.3);
    assert_eq!(pace(Some(&game.get::<Casting>(player)), None, None), 0.0);
    game.apply(player, StatusId::Silenced.def());
    game.steps(1);
    assert!(interrupted(&game, player, spell));
    assert!(!game.has::<Casting>(player));
    assert_eq!(game.get::<Mana>(player), before);
    assert_eq!(game.get::<Cooldowns>(player).remaining(spell), 28.0);
}

#[test]
fn controls_prevent_starting_and_forget_buffered_spells() {
    for status in [StatusId::Silenced, StatusId::Stunned] {
        let mut game = Game::new();
        let player = game.player();
        game.apply(player, status.def());
        game.cast(player, SpellId::Meteor, START, None);
        game.command_from(
            player,
            PlayerCommand::Cast {
                // The one that the shoes offer.
                spell: SpellId::Roll,
                aim: Aim {
                    point: START,
                    second_point: None,
                    unit: None,
                },
            },
        );
        game.steps(1);
        game.set(player, Statuses::default());
        game.seconds(0.3);
        assert!(!game.has::<Casting>(player));
        let cooldowns = game.get::<Cooldowns>(player);
        assert!(cooldowns.is_ready(SpellId::Meteor));
        assert!(cooldowns.is_ready(SpellId::Roll));
    }
}

#[test]
fn roots_block_only_leaps_and_a_push_breaks_a_cast() {
    let mut game = Game::new();
    let player = game.player();
    game.apply(player, StatusId::Rooted.def());
    game.cast(player, SpellId::Roll, START + Vec2::X, None);
    game.cast(player, SpellId::MirrorStep, START + Vec2::X, None);
    game.cast(player, SpellId::Meteor, START, None);
    game.steps(2);
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Roll));
    // The step through the mirror takes a while to cast: it did not even begin.
    assert_eq!(game.get::<Casting>(player).spell, SpellId::Meteor);
    game.set(player, Shove::forced(Vec2::Y, 1.0, 0.3));
    game.steps(1);
    assert!(interrupted(&game, player, SpellId::Meteor));
}

#[test]
fn stopping_a_channel_discards_only_its_remaining_steps() {
    for silence in [false, true] {
        let mut game = Game::new();
        let player = game.player();
        let spell = SpellId::FireTongue;
        let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 3.0);
        game.cast(player, spell, START + Vec2::X, None);
        game.seconds(0.1);
        let channel = game.get::<Channeling>(player);
        let health = game.health(enemy);
        assert!(health < game.full_health(enemy));
        if silence {
            game.apply(player, StatusId::Silenced.def());
        } else {
            game.command_from(player, PlayerCommand::Stop);
        }
        game.steps(1);
        assert_eq!(interrupted(&game, player, spell), silence);
        assert!(!game.has::<Channeling>(player));
        assert!(!game.get::<Cooldowns>(player).is_ready(spell));
        let mana = game.get::<Mana>(player);
        assert!(mana.current < mana.max - 25.0);
        let world = game.app.world_mut();
        assert!(
            !world
                .query::<&ActiveSpell>()
                .iter(world)
                .any(|active| { active.caster == player && active.cast == channel.cast })
        );
        // Two more steps would have hit, but the burn has not ticked yet.
        game.seconds(0.6);
        assert_eq!(game.health(enemy), health);
    }
}

#[test]
fn the_cone_moves_with_the_caster_and_only_effortless_spells_can_join_it() {
    let mut game = Game::new();
    let player = game.player();
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::Y * 8.0 + Vec2::X * 3.0);
    game.cast(player, SpellId::FireTongue, START + Vec2::X, None);
    game.steps(2);
    assert_eq!(game.health(enemy), game.full_health(enemy));
    game.place(player, START + Vec2::Y * 8.0);
    game.command_from(player, PlayerCommand::MoveTo(START + Vec2::Y * 12.0));
    game.cast(player, SpellId::Meteor, START, None);
    game.cast(player, SpellId::Stomp, START, None);
    game.cast(player, SpellId::Rush, START, None);
    game.seconds(0.3);
    let channel = game.get::<Channeling>(player);
    assert_eq!(channel.spell, SpellId::FireTongue);
    assert_eq!(pace(None, Some(&channel), None), 0.6);
    assert_eq!(pace(None, Some(&channel), Some(&Standing(0.1))), 0.0);
    assert!(!game.has::<Casting>(player));
    assert!(game.get::<Cooldowns>(player).is_ready(SpellId::Stomp));
    assert!(game.has_status(player, StatusId::Rushing.def()));
    assert!(game.get::<Position>(player).0.y > START.y + 8.0);
    assert!(game.health(enemy) < game.full_health(enemy));
    game.seconds(2.5);
    assert!(!game.has::<Channeling>(player));
}

#[test]
fn a_dance_survives_an_order_to_walk_but_not_stop() {
    let mut game = Game::new();
    let player = game.player();
    let spell = SpellId::RunicDance;
    game.cast(player, spell, START + Vec2::X, None);
    game.steps(2);
    game.command_from(player, PlayerCommand::MoveTo(START + Vec2::Y * 5.0));
    game.seconds(0.4);
    assert_eq!(game.get::<Channeling>(player).spell, spell);
    // It still runs where it was aimed.
    let run = game.get::<Position>(player).0 - START;
    assert!(run.x > 2.0 && run.y.abs() < 0.001, "{run}");

    game.command_from(player, PlayerCommand::Stop);
    game.steps(2);
    assert!(!game.has::<Channeling>(player));
    assert!(!game.has::<Shove>(player));
    assert!(!game.get::<Cooldowns>(player).is_ready(spell));
    let stopped = game.get::<Position>(player).0;
    game.seconds(0.6);
    assert_eq!(game.get::<Position>(player).0, stopped);
}
