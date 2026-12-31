//! Trees, rocks and towers become transparent when somebody is behind them. High
//! ground does it on its own: see `scene/ground.rs`.

use bevy::prelude::*;

use super::{
    DrawSet, Drawn,
    dungeons::Unseen,
    scene::props::Look,
    sprites::{half_width, height},
};
use crate::{
    actors::{ActorKind, Position},
    combat::damage::Dead,
    items::sack::Sack,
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

/// Something that can hide who stands behind it, and the space it takes on the
/// screen.
#[derive(Component)]
pub(super) struct Cover {
    pub(super) bounds: Rect,
    /// As [`Map::depth`] gives it.
    pub(super) depth: f32,
}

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
    sacks: Query<&Position, With<Sack>>,
    animals: Query<&Position, With<Parked>>,
    mut pictures: Query<(&Cover, &mut Sprite)>,
    mut models: Query<(&Cover, &mut Look), Without<Sprite>>,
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
        .chain(sacks.iter().map(|at| body(at.0, 6.0, 14.0, OVER_OTHERS)))
        .chain(animals.iter().map(|at| body(at.0, 16.0, 30.0, OVER_OTHERS)))
        .collect();
    let step = time.delta_secs() / FADE_TIME;
    let faded = |alpha: f32, target: f32| alpha + (target - alpha).clamp(-step, step);

    for (cover, mut sprite) in &mut pictures {
        let alpha = sprite.color.alpha();
        let target = opacity(cover, &bodies);
        if alpha != target {
            sprite.color.set_alpha(faded(alpha, target));
        }
    }
    for (cover, mut look) in &mut models {
        let target = 1.0 - opacity(cover, &bodies);
        if look.0.clear != target {
            look.0.clear = faded(look.0.clear, target);
        }
    }
}

/// The lowest one wanted by who is behind.
fn opacity(cover: &Cover, bodies: &[Body]) -> f32 {
    let bounds = cover.bounds.inflate(-LOOSE);
    bodies
        .iter()
        .filter(|body| body.depth < cover.depth)
        .filter(|body| !bounds.intersect(body.area).is_empty())
        .map(|body| body.opacity)
        .fold(1.0, f32::min)
}
