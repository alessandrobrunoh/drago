//! Characters, chest and items on the ground: which frame to show and where.

mod animate;
mod attached;
mod clips;
mod dress;
mod items;
#[cfg(test)]
mod tests;

pub use animate::Visual;

use bevy::prelude::*;

use super::{DrawSet, atlas::Frame, frames};
use crate::{actors::ActorKind, state::AppState};
use animate::{animate, read_events};
use attached::{place_shadows, show_weapon, update_auras, update_bars, update_stars};
use clips::VIEW;
use dress::dress_characters;
use items::{dress_items, float_items, spawn_chest, update_chest};

const BAR_WIDTH: f32 = 20.0;

/// A step on the ground, to raise some dust and to be heard.
#[derive(Message, Clone, Copy, Debug)]
pub struct Footstep {
    pub at: Vec2,
    pub kind: ActorKind,
}

#[derive(Component)]
struct Shadow;
#[derive(Component)]
struct WeaponSprite;
#[derive(Component)]
struct Bar;
#[derive(Component)]
struct BarFill;
#[derive(Component)]
struct Stars;
/// Glow around the feet of who has a status.
#[derive(Component)]
struct Aura;

pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Footstep>()
            .add_systems(OnEnter(AppState::Playing), spawn_chest)
            .add_systems(
                Update,
                (
                    (dress_characters, dress_items).in_set(DrawSet::Dress),
                    (
                        read_events,
                        animate,
                        place_shadows,
                        show_weapon,
                        update_bars,
                        update_stars,
                        update_auras,
                        update_chest,
                        float_items,
                    )
                        .chain()
                        .in_set(DrawSet::Place)
                        .after(super::follow_player),
                ),
            );
    }
}

/// Height of a character, to place what floats over its head.
pub fn height(kind: ActorKind) -> f32 {
    match kind {
        ActorKind::Dragon => 72.0,
        _ => 34.0,
    }
}

/// Strip and mirroring for each eighth of a turn, from the ground's X axis.
fn view(sector: usize) -> (usize, bool) {
    const VIEWS: [(usize, bool); 8] = [
        (1, false),
        (0, false),
        (1, true),
        (2, true),
        (3, true),
        (4, false),
        (3, false),
        (2, false),
    ];
    VIEWS[sector % 8]
}

fn frame_of(kind: ActorKind, view: usize, index: usize) -> &'static Frame {
    match frames::body(kind) {
        Some(strip) => &strip[view * VIEW + index],
        None => &frames::DRAGON[view][index],
    }
}
