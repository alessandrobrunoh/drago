//! Waves that grow around who casts them, and what one can hide behind.

mod common;

use bevy::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::ActorKind,
    combat::{damage::Shielded, projectile::Missile, spells::SpellId},
    world::grid::{Map, Prop, tile_of},
};

/// Time for the cast and for the whole way of the wave.
const WHOLE: f64 = 3.0;

/// Somebody beats at the start, away from the player.
fn beat(game: &mut Game) -> Entity {
    let player = game.player();
    game.place(player, START - Vec2::X * 30.0);
    let caster = game.dummy(ActorKind::Player, START);
    game.cast(caster, SpellId::Heartbeat, START, None);
    caster
}

fn put(game: &mut Game, at: Vec2, prop: Prop) {
    let mut map = game.resource_mut::<Map>();
    map.tile_mut(tile_of(at)).unwrap().set_prop(Some(prop));
}

#[test]
fn only_what_is_tall_shelters_from_a_wave() {
    let mut game = Game::new();
    put(&mut game, START + Vec2::X * 4.0, Prop::Pillar);
    put(&mut game, START + Vec2::Y * 4.0, Prop::Stump);
    let hidden = game.dummy(ActorKind::Goblin, START + Vec2::X * 6.0);
    let behind_a_stump = game.dummy(ActorKind::Goblin, START + Vec2::Y * 6.0);
    let in_the_open = game.dummy(ActorKind::Goblin, START - Vec2::Y * 6.0);
    // In front of the pillar, not behind it.
    let on_this_side = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.5);
    let far = game.dummy(ActorKind::Goblin, START - Vec2::X * 15.0);
    let shielded = game.dummy(ActorKind::Goblin, START - Vec2::X * 4.0);
    game.set(shielded, Shielded);
    let full = game.health(hidden);
    beat(&mut game);
    game.seconds(WHOLE);
    for safe in [hidden, far, shielded] {
        assert_eq!(game.health(safe), full);
    }
    for hit in [behind_a_stump, in_the_open, on_this_side] {
        assert!(game.health(hit) < full);
    }
    let world = game.app.world_mut();
    assert_eq!(world.query::<&Missile>().iter(world).count(), 0);
}

#[test]
fn a_wave_takes_time_and_passes_once() {
    let mut game = Game::new();
    let near = game.dummy(ActorKind::Dragon, START + Vec2::X * 3.0);
    let far = game.dummy(ActorKind::Dragon, START - Vec2::X * 11.0);
    let full = game.health(near);
    beat(&mut game);
    let cast = SpellId::Heartbeat.def().cast_time;
    game.seconds(f64::from(cast) + 0.5);
    let once = game.health(near);
    assert!(once < full);
    assert_eq!(game.health(far), full);
    game.seconds(0.9);
    assert!(game.health(far) < full);
    // What it lost in the meantime is only the fire.
    assert!(once - game.health(near) < full - once);
}

#[test]
fn a_wave_ends_with_who_casts_it() {
    let mut game = Game::new();
    let far = game.dummy(ActorKind::Goblin, START - Vec2::X * 11.0);
    let full = game.health(far);
    let caster = beat(&mut game);
    let cast = SpellId::Heartbeat.def().cast_time;
    game.seconds(f64::from(cast) + 0.3);
    game.set_health(caster, 0.0);
    game.seconds(WHOLE);
    assert_eq!(game.health(far), full);
}
