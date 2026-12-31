//! Names on the border of the screen, towards the companions who are out of it.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{GREEN, INK, RED, TEXT, label, minimap::Area, set_text, shown};
use crate::{
    actors::{Player, Position},
    config::TEAM_SIZE,
    online::LocalPlayer,
    render::{DrawSet, Drawn, atlas::Atlas, dungeons::Unseen, scene::lens::Lens},
    selection::Tracked,
    social::Companions,
    state::AppState,
    world::grid::Map,
};

/// Tiles within which everybody has a name here. The server tells where they are
/// at every moment only when they are near.
const NEAR: f32 = 30.0;
const SIZE: Vec2 = Vec2::new(150.0, 26.0);
/// Free space around the names: above there are the badges, below the spells.
const SIDES: f32 = 12.0;
const ABOVE: f32 = 118.0;
const BELOW: f32 = 150.0;
/// The small map, and what is written over it.
const CORNER: Vec2 = Vec2::new(250.0, 310.0);

/// Their number is that of the companion.
#[derive(Component)]
struct Tag(usize);

pub(super) struct CompanionsPlugin;

impl Plugin for CompanionsPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn)
            .add_systems(
                Update,
                update
                    // The camera is already in its place.
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

fn spawn(mut commands: Commands, atlas: Res<Atlas>) {
    for index in 0..TEAM_SIZE {
        commands.spawn((
            Tag(index),
            Node {
                position_type: PositionType::Absolute,
                width: px(SIZE.x),
                height: px(SIZE.y),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Visibility::Hidden,
            // Under every window and every bar.
            GlobalZIndex(-1),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
            children![(
                Node {
                    padding: UiRect::axes(px(8), px(0)),
                    border_radius: super::style::ROUND,
                    ..default()
                },
                BackgroundColor(INK.with_alpha(0.9)),
                label(&atlas, "", 21.0, GREEN),
                TextLayout::no_wrap(),
            )],
        ));
    }
}

fn update(
    (map, lens): (Res<Map>, Res<Lens>),
    companions: Res<Companions>,
    tracked: Res<Tracked>,
    scale: Res<UiScale>,
    window: Single<&Window, With<PrimaryWindow>>,
    camera: Single<(&Camera, &Transform), With<Camera2d>>,
    me: Single<&Position, With<LocalPlayer>>,
    people: Query<(&Player, &Drawn), Without<Unseen>>,
    mut tags: Query<(&Tag, &mut Node, &mut Visibility, &Children)>,
    mut texts: Query<(&mut Text, &mut TextColor)>,
) {
    let (camera, transform) = *camera;
    let transform = GlobalTransform::from(*transform);
    let screen = window.size() / scale.0;
    for (tag, mut node, mut visibility, children) in &mut tags {
        let place = companions.0.get(tag.0).and_then(|companion| {
            if Area::around(companion.position) != Area::around(me.0) {
                return None;
            }
            // Who is near is known better than from the news of each second.
            let at = people
                .iter()
                .find(|(player, _)| player.name == companion.name)
                .map_or(companion.position, |(_, drawn)| drawn.0);
            let distance = at.distance(me.0);
            let is_chosen = tracked.name.as_ref() == Some(&companion.name);
            if distance > NEAR && !is_chosen {
                return None;
            }
            let point = lens.feet(&map, at).extend(0.0);
            let point = camera.world_to_viewport(&transform, point).ok()? / scale.0;
            let place = border(point, screen)?;
            let text = if is_chosen {
                format!("{}   {distance:.0}", companion.name)
            } else {
                companion.name.clone()
            };
            let color = match (companion.health > 0.0, is_chosen) {
                (false, _) => RED.lighter(0.24),
                (true, true) => TEXT,
                (true, false) => GREEN.lighter(0.15),
            };
            Some((place, text, color))
        });
        visibility.set_if_neq(shown(place.is_some()));
        let Some((place, value, wanted)) = place else {
            continue;
        };
        let (left, top) = (px(place.x), px(place.y));
        if node.left != left || node.top != top {
            node.left = left;
            node.top = top;
        }
        for child in children {
            if let Ok((mut text, mut color)) = texts.get_mut(*child) {
                set_text(&mut text, value.clone());
                color.set_if_neq(TextColor(wanted));
            }
        }
    }
}

/// Top left corner of the name of who stands at `point`, or nothing for who is
/// on the screen, with the name over the head.
fn border(point: Vec2, screen: Vec2) -> Option<Vec2> {
    if Rect::from_corners(Vec2::ZERO, screen).contains(point) {
        return None;
    }
    let from = Vec2::new(SIDES, ABOVE);
    let to = screen - SIZE - Vec2::new(SIDES, BELOW);
    let middle = (from + to) / 2.0;
    let half = ((to - from) / 2.0).max(Vec2::ONE);
    // Along the line that goes to them, up to the first border.
    let way = point - SIZE / 2.0 - middle;
    let times = (half / way.abs().max(Vec2::splat(0.001))).min_element();
    let mut place = middle + way * times.min(1.0);
    let corner = screen - CORNER;
    if place.x + SIZE.x > corner.x && place.y + SIZE.y > corner.y {
        // Beside the small map, or above it: whichever is nearer.
        let (left, up) = (corner.x - SIZE.x, corner.y - SIZE.y);
        if place.x - left < place.y - up {
            place.x = left;
        } else {
            place.y = up;
        }
    }
    Some(place.round())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCREEN: Vec2 = Vec2::new(1280.0, 720.0);

    #[test]
    fn who_is_on_the_screen_has_no_name_on_its_border() {
        assert_eq!(border(SCREEN / 2.0, SCREEN), None);
        assert_eq!(border(Vec2::new(5.0, 5.0), SCREEN), None);
    }

    #[test]
    fn names_are_on_the_right_side_and_cover_no_corner() {
        let map = Rect::from_corners(SCREEN - CORNER, SCREEN);
        let free = Rect::from_corners(Vec2::ZERO, SCREEN);
        for turn in 0..32 {
            let way = Vec2::from_angle(turn as f32 / 32.0 * std::f32::consts::TAU);
            let place = border(SCREEN / 2.0 + way * 5000.0, SCREEN).expect("far away");
            let name = Rect::from_corners(place, place + SIZE);
            assert!(name.intersect(map).is_empty(), "{way}: {name:?}");
            assert!(free.contains(name.min) && free.contains(name.max));
            assert!(name.min.y >= ABOVE - 1.0);
            assert!((name.center() - SCREEN / 2.0).dot(way) > 0.0);
        }
    }
}
