//! What is left in a tree or in a rock, over it, while somebody gathers there.

use bevy::{platform::collections::HashMap, prelude::*, sprite::Anchor};
use drago_rules::gathering::{Deposit, Gathering, pieces_left};

use super::{DrawSet, Zoom, atlas::Atlas, names, scene::lens::Foot, snapped};
use crate::{
    combat::damage::Dead,
    config::PIECES,
    online::LocalPlayer,
    state::AppState,
    ui::{GOLD, INK, TEXT},
    world::{
        grid::{Map, tile_center},
        iso::LAYER_LABEL,
    },
};

/// Pixels of a full bar.
const WIDTH: f32 = 26.0;
/// Pixels from the ground to the bar.
const RISE: f32 = 44.0;

/// The bar over a tile, with the pieces written on it.
#[derive(Component)]
struct Meter {
    at: IVec2,
    left: u8,
}

/// The part that grows with the next piece.
#[derive(Component)]
struct Fill;

pub struct GatheringPlugin;

impl Plugin for GatheringPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show_meters.in_set(DrawSet::Effects));
    }
}

fn show_meters(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    people: Query<(&Gathering, Has<LocalPlayer>), Without<Dead>>,
    deposits: Query<&Deposit>,
    meters: Query<(Entity, &Meter, &Children)>,
    mut fills: Query<&mut Sprite, With<Fill>>,
) {
    // One for each tile, with the piece of the player if there are more people.
    let mut wanted: HashMap<IVec2, f32> = HashMap::default();
    for (gathering, is_me) in &people {
        let progress = gathering.progress();
        if is_me {
            wanted.insert(gathering.at, progress);
        } else {
            wanted.entry(gathering.at).or_insert(progress);
        }
    }
    for (entity, meter, parts) in &meters {
        let is_right = !zoom.is_changed() && meter.left == pieces_left(meter.at, deposits);
        let Some(progress) = wanted.get(&meter.at).copied().filter(|_| is_right) else {
            commands.entity(entity).despawn();
            continue;
        };
        wanted.remove(&meter.at);
        for part in parts {
            if let Ok(mut fill) = fills.get_mut(*part) {
                let size = Some(size(progress));
                if fill.custom_size != size {
                    fill.custom_size = size;
                }
            }
        }
    }
    for (at, progress) in wanted {
        let left = pieces_left(at, deposits);
        let place = snapped(&map, tile_center(at)) + Vec2::new(0.0, RISE);
        commands
            .spawn((
                Meter { at, left },
                Foot(tile_center(at)),
                Sprite::from_color(INK, Vec2::new(WIDTH + 1.6, 5.0)),
                Transform::from_translation(place.extend(LAYER_LABEL)),
                DespawnOnExit(AppState::Playing),
            ))
            .with_children(|parts| {
                parts.spawn((
                    Fill,
                    Sprite::from_color(GOLD, size(progress)),
                    Anchor::CENTER_LEFT,
                    Transform::from_xyz(-WIDTH / 2.0, 0.0, 0.01),
                ));
                let pieces = format!("{left}/{PIECES}");
                parts.spawn(names::line(&atlas, &zoom, &pieces, TEXT, 8.0));
            });
    }
}

/// Whole pixels, like the rest of the picture.
fn size(progress: f32) -> Vec2 {
    Vec2::new((WIDTH * progress).round(), 3.4)
}
