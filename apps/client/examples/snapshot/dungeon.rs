//! The first floor and the lair of each dungeon.

use bevy::prelude::*;
use drago_client::dungeons::{DungeonId, Slot, Storey};

use super::place_player;

fn slot_of(dungeon: DungeonId) -> Slot {
    Slot::all()
        .find(|slot| slot.dungeon() == dungeon)
        .expect("every dungeon has a copy")
}

fn arrive(world: &mut World, storey: Storey) {
    place_player(world, storey.layout().arrival);
}

/// Among its enemies, where the furniture is.
fn go_inside(world: &mut World, storey: Storey) {
    let layout = storey.layout();
    let middle = layout.mobs.get(layout.mobs.len() / 2);
    place_player(world, middle.map_or(layout.arrival, |(_, at)| *at));
}

fn go_to_lair(world: &mut World, slot: Slot) {
    let lair = slot.lair();
    place_player(world, lair.boss.move_towards(lair.chest, -3.0));
}

pub fn dragon(world: &mut World) {
    arrive(world, slot_of(DungeonId::DeadDragon).first());
}

pub fn dragon_inside(world: &mut World) {
    go_inside(world, slot_of(DungeonId::DeadDragon).first());
}

pub fn dragon_lair(world: &mut World) {
    go_to_lair(world, slot_of(DungeonId::DeadDragon));
}

pub fn ball(world: &mut World) {
    arrive(world, slot_of(DungeonId::Masquerade).first());
}

pub fn ball_inside(world: &mut World) {
    go_inside(world, slot_of(DungeonId::Masquerade).first());
}

pub fn ball_lair(world: &mut World) {
    go_to_lair(world, slot_of(DungeonId::Masquerade));
}

pub fn light(world: &mut World) {
    arrive(world, slot_of(DungeonId::Lighthouse).first());
}

pub fn light_inside(world: &mut World) {
    go_inside(world, slot_of(DungeonId::Lighthouse).first());
}

pub fn light_lair(world: &mut World) {
    go_to_lair(world, slot_of(DungeonId::Lighthouse));
}
