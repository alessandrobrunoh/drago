//! What we have just earned, written for a moment over our head.

use bevy::{prelude::*, sprite::Anchor};

use crate::{
    actors::ActorKind,
    fame::Fame,
    gold::Gold,
    mounts::Riding,
    online::LocalPlayer,
    render::{
        Drawn, Zoom,
        atlas::{Atlas, Frame, Sheet, set_color},
        frames::{FAME_ICON, GOLD_ICON},
        sprites::height,
    },
    state::AppState,
    ui::{FAME, GOLD, number_text},
    world::{grid::Map, iso::LAYER_LABEL},
};

/// Seconds from when it appears to when it is gone.
const LIFE: f32 = 1.6;
/// Seconds in which what comes next is added to the same text.
const JOINS: f32 = 0.6;
/// Sizes, in art pixels.
const RISE: f32 = 26.0;
const SIZE: f32 = 12.0;
const ROW: f32 = 13.0;
/// Over the name and the bars.
const ABOVE: f32 = 22.0;
/// Between the picture and the text.
const SPACE: f32 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Earned {
    Gold,
    Fame,
}

impl Earned {
    const ALL: [Self; 2] = [Self::Gold, Self::Fame];

    fn icon(self) -> &'static Frame {
        match self {
            Self::Gold => &GOLD_ICON[0][0],
            Self::Fame => &FAME_ICON[0][0],
        }
    }

    fn color(self) -> Color {
        match self {
            Self::Gold => GOLD,
            Self::Fame => FAME,
        }
    }
}

/// How much we had when we looked last, for each of [`Earned::ALL`].
#[derive(Default)]
pub(super) struct Known {
    player: Option<Entity>,
    amounts: [Option<u64>; 2],
}

impl Known {
    /// How much more there is now. What one has from the start is no news.
    fn look(&mut self, player: Entity, now: [Option<u64>; 2]) -> [u64; 2] {
        if self.player != Some(player) {
            *self = Self {
                player: Some(player),
                amounts: now,
            };
        }
        let mut more = [0; 2];
        for ((more, known), now) in more.iter_mut().zip(&mut self.amounts).zip(now) {
            if let (Some(known), Some(now)) = (*known, now) {
                *more = now.saturating_sub(known);
            }
            *known = now;
        }
        more
    }
}

#[derive(Component)]
pub(super) struct GainText {
    what: Earned,
    amount: u64,
    age: f32,
}

fn text(amount: u64) -> String {
    format!("+{}", number_text(amount))
}

/// Side of a picture. Each of its pixels covers whole pixels of the screen.
fn icon_scale(zoom: &Zoom) -> f32 {
    (zoom.pixels / 2.0).round().max(1.0) / zoom.pixels
}

pub(super) fn show_gains(
    mut commands: Commands,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    player: Single<(Entity, Option<&Gold>, Option<&Fame>), With<LocalPlayer>>,
    mut known: Local<Known>,
    mut visible: Query<(Entity, &mut GainText, &Children)>,
    mut labels: Query<&mut Text2d>,
) {
    let (me, gold, fame) = *player;
    let more = known.look(me, [gold.map(|gold| gold.0), fame.map(|fame| fame.0)]);
    for (what, more) in Earned::ALL.into_iter().zip(more) {
        if more == 0 {
            continue;
        }
        let recent = visible
            .iter_mut()
            .find(|(_, gain, _)| gain.what == what && gain.age < JOINS);
        if let Some((entity, mut gain, parts)) = recent {
            gain.amount += more;
            for id in std::iter::once(entity).chain(parts.iter()) {
                if let Ok(mut label) = labels.get_mut(id) {
                    label.0 = text(gain.amount);
                }
            }
            continue;
        }
        let icon = icon_scale(&zoom);
        let (picture, _) = atlas.sprite(Sheet::Effects, what.icon());
        let left = what.icon().size().x / 2.0 * icon + SPACE;
        commands.spawn((
            GainText {
                what,
                amount: more,
                age: 0.0,
            },
            Text2d::new(text(more)),
            // Drawn at the size it has on the window, to stay sharp.
            atlas.font(SIZE / zoom.scale),
            TextColor(what.color()),
            Anchor::CENTER_LEFT,
            Transform::from_scale(Vec3::splat(zoom.scale)),
            Visibility::Hidden,
            DespawnOnExit(AppState::Playing),
            children![
                (
                    atlas.text_shadow(text(more), SIZE, zoom.scale),
                    Anchor::CENTER_LEFT,
                ),
                (
                    picture,
                    Anchor::CENTER,
                    Transform::from_xyz(-left / zoom.scale, 0.0, 0.0)
                        .with_scale(Vec3::splat(icon / zoom.scale)),
                ),
            ],
        ));
    }
}

pub(super) fn move_gains(
    mut commands: Commands,
    time: Res<Time>,
    zoom: Res<Zoom>,
    map: Res<Map>,
    player: Single<(&Drawn, Has<Riding>), With<LocalPlayer>>,
    mut texts: Query<(
        Entity,
        &mut GainText,
        &mut Transform,
        &mut TextColor,
        &mut Visibility,
        &Children,
    )>,
    mut shadows: Query<&mut TextColor, Without<GainText>>,
    mut pictures: Query<&mut Sprite>,
) {
    let (drawn, is_riding) = *player;
    let head =
        map.to_screen(drawn.0) + Vec2::new(0.0, height(ActorKind::Player, is_riding) + ABOVE);
    for (entity, mut gain, mut transform, mut color, mut visibility, parts) in &mut texts {
        gain.age += time.delta_secs();
        let part = gain.age / LIFE;
        if part >= 1.0 {
            commands.entity(entity).despawn();
            continue;
        }
        visibility.set_if_neq(Visibility::Inherited);
        // Fast at first, then almost still.
        let way = 1.0 - (1.0 - part).powi(3);
        let row = if gain.what == Earned::Fame { ROW } else { 0.0 };
        // The picture and the text together are over the head.
        let picture = gain.what.icon().size().x * icon_scale(&zoom) + SPACE;
        let at = head + Vec2::new((picture - width(gain.amount)) / 2.0, row + RISE * way);
        transform.translation = at.extend(LAYER_LABEL);
        let strength = ((1.0 - part) * 3.0).min(1.0);
        color.0.set_alpha(strength);
        for part in parts {
            // Faster than the text, or it would turn dark while it fades.
            if let Ok(mut shadow) = shadows.get_mut(*part) {
                shadow.0.set_alpha(strength * strength * 0.9);
            }
            if let Ok(mut picture) = pictures.get_mut(*part) {
                set_color(&mut picture, Color::WHITE.with_alpha(strength));
            }
        }
    }
}

/// Of the text, in art pixels: the digits of the font are all as wide.
fn width(amount: u64) -> f32 {
    text(amount)
        .chars()
        .map(|sign| if sign == '.' { 0.2 } else { 0.4 })
        .sum::<f32>()
        * SIZE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_what_is_earned_is_news() {
        let mut world = World::new();
        let (me, other) = (world.spawn_empty().id(), world.spawn_empty().id());
        let mut known = Known::default();
        assert_eq!(known.look(me, [Some(500), None]), [0, 0], "from the start");
        assert_eq!(known.look(me, [Some(500), Some(9)]), [0, 0], "just arrived");
        assert_eq!(known.look(me, [Some(650), Some(29)]), [150, 20]);
        assert_eq!(known.look(me, [Some(100), Some(29)]), [0, 0], "spent");
        assert_eq!(known.look(me, [Some(130), Some(29)]), [30, 0]);
        assert_eq!(known.look(other, [Some(900), Some(90)]), [0, 0], "another");
    }

    #[test]
    fn large_numbers_are_whole() {
        assert_eq!(text(300_000), "+300.000");
    }
}
