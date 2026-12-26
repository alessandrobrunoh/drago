//! Trees, rocks, towers and high ground become transparent when somebody is
//! behind them.

use bevy::prelude::*;

use super::{
    DrawSet, Drawn,
    dungeons::Unseen,
    sprites::{half_width, height},
};
use crate::{
    actors::{ActorKind, Position},
    combat::damage::Dead,
    items::drops::GroundItem,
    mounts::{Parked, Riding},
    online::LocalPlayer,
    world::grid::Map,
};

/// Opacity of what hides the player, and of what hides anything else.
const OVER_ME: f32 = 0.25;
const OVER_OTHERS: f32 = 0.5;
/// Seconds to become transparent or solid again.
const FADE_TIME: f32 = 0.2;
/// Pictures are rarely full up to their borders.
const LOOSE: f32 = 3.0;

/// A picture that can hide who stands behind it, and the space it takes.
#[derive(Component)]
pub(super) struct Cover {
    pub(super) bounds: Rect,
}

/// The back edge of high ground, drawn once more over who walks behind it. The
/// same picture is already part of the ground, so it is needed only then.
#[derive(Component)]
pub(super) struct Rim;

/// Someone or something that must stay visible.
struct Body {
    area: Rect,
    depth: f32,
    opacity: f32,
}

pub struct CoverPlugin;

impl Plugin for CoverPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, reveal.in_set(DrawSet::Effects));
    }
}

type Characters<'w, 's> = Query<
    'w,
    's,
    (
        &'static Drawn,
        &'static ActorKind,
        Has<LocalPlayer>,
        Has<Dead>,
        Has<Riding>,
    ),
    Without<Unseen>,
>;

fn reveal(
    time: Res<Time>,
    map: Res<Map>,
    characters: Characters,
    items: Query<&Position, With<GroundItem>>,
    animals: Query<&Position, With<Parked>>,
    mut pictures: Query<(&Cover, &Transform, &mut Sprite)>,
    mut rims: Query<
        (
            &Cover,
            &Transform,
            &MeshMaterial2d<ColorMaterial>,
            &mut Visibility,
        ),
        (With<Rim>, Without<Sprite>),
    >,
    mut materials: ResMut<Assets<ColorMaterial>>,
) {
    let body = |at: Vec2, half: f32, tall: f32, opacity: f32| {
        let feet = map.to_screen(at);
        let from = feet - Vec2::new(half, 3.0);
        Body {
            area: Rect::from_corners(from, feet + Vec2::new(half, tall)),
            depth: map.depth(at),
            opacity,
        }
    };
    let bodies: Vec<Body> = characters
        .iter()
        .filter(|(.., is_me, dead, _)| *is_me || !dead)
        .map(|(drawn, kind, is_me, _, is_riding)| {
            // A little more room for who is looking.
            let half = half_width(*kind, is_riding) + if is_me { 2.0 } else { -1.0 };
            let opacity = if is_me { OVER_ME } else { OVER_OTHERS };
            body(drawn.0, half, height(*kind, is_riding), opacity)
        })
        .chain(items.iter().map(|at| body(at.0, 6.0, 14.0, OVER_OTHERS)))
        .chain(animals.iter().map(|at| body(at.0, 16.0, 30.0, OVER_OTHERS)))
        .collect();
    let step = time.delta_secs() / FADE_TIME;
    let faded = |alpha: f32, target: f32| alpha + (target - alpha).clamp(-step, step);

    for (cover, transform, mut sprite) in &mut pictures {
        let alpha = sprite.color.alpha();
        let target = opacity(cover, transform, &bodies).unwrap_or(1.0);
        if alpha != target {
            sprite.color.set_alpha(faded(alpha, target));
        }
    }
    for (cover, transform, material, mut visibility) in &mut rims {
        let target = opacity(cover, transform, &bodies);
        if target.is_none() && *visibility == Visibility::Hidden {
            continue;
        }
        let Some(alpha) = materials.get(&material.0).map(|it| it.color.alpha()) else {
            continue;
        };
        let target = target.unwrap_or(1.0);
        visibility.set_if_neq(if target == 1.0 && alpha == 1.0 {
            Visibility::Hidden
        } else {
            Visibility::Inherited
        });
        if alpha != target
            && let Some(mut material) = materials.get_mut(&material.0)
        {
            material.color.set_alpha(faded(alpha, target));
        }
    }
}

/// The lowest one wanted by who is behind, if anybody is.
fn opacity(cover: &Cover, transform: &Transform, bodies: &[Body]) -> Option<f32> {
    let bounds = cover.bounds.inflate(-LOOSE);
    bodies
        .iter()
        .filter(|body| body.depth < transform.translation.z)
        .filter(|body| !bounds.intersect(body.area).is_empty())
        .map(|body| body.opacity)
        .reduce(f32::min)
}
