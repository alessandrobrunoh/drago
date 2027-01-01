mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{ActorKind, Mover, Position},
    combat::{
        damage::{Dead, Shielded},
        projectile::Missile,
        spells::{SpellId, StatusId},
    },
    world::grid::Map,
};

fn shoot(game: &mut Game, spell: SpellId) -> Entity {
    let player = game.player();
    game.place(player, START - Vec2::X * 10.0);
    let caster = game.dummy(ActorKind::Player, START);
    game.cast(caster, spell, START + Vec2::X * 8.0, None);
    caster
}

fn missiles(game: &mut Game) -> usize {
    let world = game.app.world_mut();
    world.query::<&Missile>().iter(world).count()
}

#[test]
fn an_arrow_can_be_dodged_after_release() {
    let mut game = Game::new();
    let at = START + Vec2::X * 7.0;
    let target = game.dummy(ActorKind::Goblin, at);
    let full = game.health(target);
    shoot(&mut game, SpellId::PiercingArrow);
    game.seconds(0.25);
    assert_eq!(missiles(&mut game), 1);
    let mut mover = Mover::default();
    mover.go_to(game.resource::<Map>(), at, at + Vec2::Y * 3.0);
    game.set(target, mover);
    game.seconds(0.6);
    assert!(game.get::<Position>(target).0.y > at.y + 1.0);
    assert_eq!(game.health(target), full);
    assert_eq!(missiles(&mut game), 0);
}

#[test]
fn the_whole_fan_hits_a_close_target_once() {
    let mut game = Game::new();
    let target = game.dummy(ActorKind::Goblin, START + Vec2::X);
    let full = game.health(target);
    shoot(&mut game, SpellId::TripleArrow);
    game.seconds(0.8);
    assert!((full - game.health(target) - 80.0 / 1.3).abs() < 0.01);
    assert!(game.has_status(target, StatusId::Hampered.def()));
}

#[test]
fn the_arrow_flies_over_rocks_and_passes_shielded_targets_but_stops_at_the_first_foe() {
    let mut game = Game::new();
    game.resource_mut::<Map>()
        .tile_mut(IVec2::new(102, 100))
        .unwrap()
        .block();
    let safe = game.dummy(ActorKind::Goblin, START + Vec2::X * 3.0);
    game.set(safe, Shielded);
    let far = game.dummy(ActorKind::Goblin, START + Vec2::X * 7.0);
    let near = game.dummy(ActorKind::Goblin, START + Vec2::X * 5.0);
    let full = game.health(near);
    shoot(&mut game, SpellId::PiercingArrow);
    game.seconds(1.0);
    assert_eq!(game.health(safe), full);
    assert_eq!(game.health(far), full);
    assert!(game.health(near) < full);
}

#[test]
fn an_arrow_ends_at_its_range() {
    let mut game = Game::new();
    let target = game.dummy(ActorKind::Goblin, START + Vec2::X * 9.5);
    let full = game.health(target);
    shoot(&mut game, SpellId::PiercingArrow);
    game.seconds(1.0);
    assert_eq!(missiles(&mut game), 0);
    assert_eq!(game.health(target), full);
}

#[test]
fn arrows_end_with_the_caster() {
    let mut game = Game::new();
    let caster = shoot(&mut game, SpellId::TripleArrow);
    game.seconds(0.25);
    assert_eq!(missiles(&mut game), 3);
    game.set(caster, Dead);
    game.steps(1);
    assert_eq!(missiles(&mut game), 0);
}

#[test]
fn overlapping_bursts_hit_each_victim_once() {
    let mut game = Game::new();
    let caster = shoot(&mut game, SpellId::TripleArrow);
    game.apply(caster, StatusId::RunicFireExplosive.def());
    let mut targets = Vec::new();
    for angle in [-20.0_f32, 0.0, 20.0] {
        let at = START + Vec2::from_angle(angle.to_radians()) * 4.0;
        targets.push(game.dummy(ActorKind::Goblin, at));
    }
    let nearby = game.dummy(ActorKind::Goblin, START + Vec2::X * 5.5);
    let full = game.health(nearby);
    game.seconds(1.0);
    // Each arrow deals 80, and its burst 50 to whoever is around.
    for target in targets {
        assert!((full - game.health(target) - (80.0 + 50.0) / 1.3).abs() < 0.01);
    }
    assert!((full - game.health(nearby) - 50.0 / 1.3).abs() < 0.01);
}
