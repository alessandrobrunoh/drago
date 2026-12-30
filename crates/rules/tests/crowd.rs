mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::ActorKind,
    combat::{
        crowd::{Assailants, Focused},
        definition::Dose,
        spells::{SpellId, StatusId},
    },
};

#[test]
fn focus_counts_different_players_but_not_ticks_or_goblins() {
    let mut game = Game::new();
    let target = game.player();
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X);
    game.hit(goblin, SpellId::Slash, &[target], 122.0);
    let author = game.guest(10, START + Vec2::Y);
    game.give(target, author, Dose::new(StatusId::Burning.def()), 1);
    game.seconds(1.1);
    assert_eq!(game.get::<Assailants>(target).count(), 0);

    for (index, expected) in [100.0, 100.0, 95.0, 90.0, 85.0, 80.0, 75.0, 70.0, 70.0]
        .into_iter()
        .enumerate()
    {
        let player = game.guest(index as u64 + 1, START + Vec2::X);
        // The runic sabre ignores a part of the defence.
        game.hold_wooden_sword(player);
        for _ in 0..2 {
            game.set_health(target, 1000.0);
            // Cancel leather's +15% damage and the target's 22 defence.
            game.hit(player, SpellId::Slash, &[target], 122.0 / 1.15);
            assert!((1000.0 - game.health(target) - expected).abs() < 0.001);
        }
    }
    game.steps(1);
    assert_eq!(game.get::<Focused>(target), Focused(9));
    game.seconds(5.0);
    assert_eq!(game.get::<Focused>(target), Focused(0));
}

#[test]
fn escalation_only_counts_and_benefits_players() {
    let mut game = Game::new();
    let caster = game.player();
    // The runic sabre ignores a part of the defence.
    game.hold_wooden_sword(caster);
    let goblin = game.dummy(ActorKind::Goblin, START + Vec2::X);
    let mut targets = vec![goblin];
    for (index, expected) in [100.0, 100.0, 105.0, 110.0, 115.0, 120.0, 125.0, 125.0]
        .into_iter()
        .enumerate()
    {
        let player = game.guest(index as u64 + 1, START + Vec2::Y);
        targets.push(player);
        game.set_health(goblin, 320.0);
        let before = game.health(player);
        game.hit(caster, SpellId::Slash, &targets, 122.0 / 1.15);
        assert!((before - game.health(player) - expected).abs() < 0.001);
        assert!((320.0 - game.health(goblin) - 122.0 / 1.3).abs() < 0.001);
    }
    let before = game.health(targets[1]);
    // The same blow as a person, whatever the strength of the goblins.
    let amount = 122.0 / ActorKind::Goblin.def().stats.damage;
    game.hit(goblin, SpellId::Slash, &targets[1..], amount);
    assert!((before - game.health(targets[1]) - 100.0).abs() < 0.001);
}
