//! Spells of the plates that data alone cannot say, and their statuses.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::ActorKind,
    combat::{
        damage::Health,
        definition::EffectKind,
        shove::Shove,
        spells::{SpellId, StatusId},
        stats::Stat,
        status::{Given, Statuses},
    },
    social::Party,
};

fn shield(game: &Game, who: Entity) -> f32 {
    game.get::<Statuses>(who).shield()
}

/// People of the same party in a row, away from the player.
fn party(game: &mut Game, offsets: &[f32]) -> Vec<Entity> {
    offsets
        .iter()
        .map(|x| {
            let at = START + Vec2::new(30.0 + x, 0.0);
            let person = game.dummy(ActorKind::Player, at);
            game.set(person, Party(1));
            person
        })
        .collect()
}

#[test]
fn rally_gives_a_larger_shield_for_each_ally() {
    for (offsets, expected) in [
        (vec![0.0], 30.0),
        (vec![0.0, 2.0, 4.0], 90.0),
        // Never more than this.
        (vec![0.0, 1.0, 2.0, 3.0, 4.0, 5.0], 120.0),
    ] {
        let mut game = Game::new();
        let people = party(&mut game, &offsets);
        let far = party(&mut game, &[12.0])[0];
        let enemy = game.dummy(ActorKind::Goblin, START + Vec2::new(30.0, 2.0));
        game.cast(people[0], SpellId::Rally, START, None);
        game.steps(2);
        for person in people {
            assert_eq!(shield(&game, person), expected);
        }
        assert_eq!(shield(&game, far), 0.0);
        assert_eq!(shield(&game, enemy), 0.0);
    }
}

#[test]
fn plate_burst_breaks_the_defences_of_its_caster_even_alone() {
    for has_enemy in [false, true] {
        let mut game = Game::new();
        let caster = party(&mut game, &[0.0])[0];
        let enemy = has_enemy.then(|| {
            let at = START + Vec2::new(32.0, 0.0);
            game.dummy(ActorKind::Goblin, at)
        });
        game.cast(caster, SpellId::PlateBurst, START, None);
        game.steps(2);
        assert!(game.has_status(caster, StatusId::Pierced.def()));
        if let Some(enemy) = enemy {
            let health = game.get::<Health>(enemy);
            assert!(health.current < health.max);
            assert!(!game.has_status(enemy, StatusId::Pierced.def()));
        }
        game.seconds(4.1);
        assert!(!game.has_status(caster, StatusId::Pierced.def()));
    }
}

#[test]
fn a_lowered_visor_stops_stuns_and_silences_but_weighs() {
    let mut game = Game::new();
    let caster = party(&mut game, &[0.0])[0];
    game.cast(caster, SpellId::LoweredVisor, START, None);
    game.steps(2);
    assert!(game.has_status(caster, StatusId::Visored.def()));
    let speed = game.get::<Statuses>(caster).multiplier(Stat::Speed);
    assert_eq!(speed, 0.75);
    for control in [StatusId::Stunned, StatusId::Knocked, StatusId::Silenced] {
        assert_eq!(game.apply(caster, control.def()), Given::Refused);
    }
    assert_eq!(game.apply(caster, StatusId::Rooted.def()), Given::Added);
    game.seconds(3.1);
    assert_eq!(game.apply(caster, StatusId::Stunned.def()), Given::Added);
}

#[test]
fn who_is_planted_grows_a_shield_and_cannot_be_moved() {
    let mut game = Game::new();
    let caster = party(&mut game, &[0.0])[0];
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::new(32.0, 0.0));
    game.cast(caster, SpellId::Planted, START, None);
    game.steps(2);
    assert_eq!(shield(&game, caster), 40.0);
    game.affect(enemy, caster, EffectKind::Push(3.0));
    game.steps(1);
    assert!(!game.has::<Shove>(caster));
    game.seconds(0.6);
    assert_eq!(shield(&game, caster), 75.0);
    game.seconds(1.1);
    assert_eq!(shield(&game, caster), 150.0);
}
