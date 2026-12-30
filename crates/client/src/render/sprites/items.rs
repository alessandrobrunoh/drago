//! The dragon's chest, the sacks and the piles of Gold on the ground.

use bevy::{prelude::*, sprite::Anchor};

use super::Shadow;
use crate::{
    actors::Position,
    items::{
        chest::{AtChest, Chest},
        pile::GoldPile,
        sack::Sack,
    },
    render::{
        atlas::{Atlas, Frame, Sheet, set_frame},
        frames, standing,
    },
    state::AppState,
    world::grid::Map,
};

const CHEST_TIME: f32 = 0.4;

/// How open the lid is, from 0 to 1.
#[derive(Component)]
pub(super) struct ChestSprite(f32);

pub(super) fn spawn_chest(mut commands: Commands, atlas: Res<Atlas>, map: Res<Map>) {
    commands
        .spawn((
            ChestSprite(0.0),
            atlas.sprite(Sheet::Environment, &frames::CHEST[0][0]),
            standing(&map, map.arena.chest),
            DespawnOnExit(AppState::Playing),
        ))
        .with_child((
            Shadow,
            atlas.sprite(Sheet::Environment, &frames::SHADOW_MEDIUM[0][0]),
        ));
}

pub(super) fn update_chest(
    time: Res<Time>,
    map: Res<Map>,
    chest: Res<Chest>,
    looters: Query<&AtChest>,
    sprite: Single<(&mut ChestSprite, &mut Sprite, &mut Anchor)>,
) {
    let (mut lid, mut sprite, mut anchor) = sprite.into_inner();
    let is_used = looters.iter().any(|at| at.0 == map.arena.chest);
    let is_open = chest.is_unlocked || is_used;
    let way = if is_open { 1.0 } else { -1.0 };
    lid.0 = (lid.0 + way * time.delta_secs() / CHEST_TIME).clamp(0.0, 1.0);
    let frames = &frames::CHEST[0];
    let index = (lid.0 * (frames.len() - 1) as f32).round() as usize;
    set_frame(&mut sprite, &mut anchor, &frames[index], false);
}

pub(super) fn dress_sacks(
    mut commands: Commands,
    atlas: Res<Atlas>,
    map: Res<Map>,
    sacks: Query<(Entity, &Position), (With<Sack>, Without<Sprite>)>,
) {
    for (entity, position) in &sacks {
        commands
            .entity(entity)
            .insert((
                atlas.sprite(Sheet::Environment, &frames::SACK[0][0]),
                standing(&map, position.0),
            ))
            .with_child((
                Shadow,
                atlas.sprite(Sheet::Environment, &frames::SHADOW_SMALL[0][0]),
            ));
    }
}

/// From how much Gold a pile is drawn larger.
const PILE_SIZES: [u64; 2] = [25, 150];

/// The picture of a pile: the more Gold, the more coins.
pub fn pile_picture(amount: u64) -> &'static Frame {
    let size = PILE_SIZES.iter().filter(|&&least| amount >= least).count();
    &frames::COINS[0][size]
}

/// Coins lie flat: they have no shadow of their own.
pub(super) fn dress_piles(
    mut commands: Commands,
    atlas: Res<Atlas>,
    map: Res<Map>,
    piles: Query<(Entity, &GoldPile, &Position), Without<Sprite>>,
) {
    for (entity, pile, position) in &piles {
        commands.entity(entity).insert((
            atlas.sprite(Sheet::Environment, pile_picture(pile.amount)),
            standing(&map, position.0),
        ));
    }
}
