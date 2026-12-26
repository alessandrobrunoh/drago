//! What follows a character: shadow, weapon, health, stars and glow.

use bevy::{prelude::*, sprite::Anchor};

use super::{
    Aura, BAR_WIDTH, Bar, BarFill, Shadow, Stars, WeaponSprite, animate::Visual, clips::VIEW,
    height, view,
};
use crate::{
    actors::{ActorKind, Position},
    combat::{
        damage::{Dead, Health},
        status::Statuses,
    },
    items::inventory::Held,
    mounts::Riding,
    render::{
        atlas::{set_color, set_frame},
        frames,
    },
    world::{grid::Map, iso::LAYER_SHADOW},
};

type ShadowOwner = (
    &'static Transform,
    Option<&'static Position>,
    Option<&'static ActorKind>,
    Has<Riding>,
);

/// Shadows lie under everything, whatever the depth of their owner. On high
/// ground they stay close to it, or the edge would cover them. An animal has a
/// larger one.
pub(super) fn place_shadows(
    map: Res<Map>,
    owners: Query<ShadowOwner, Without<Shadow>>,
    mut shadows: Query<(&ChildOf, &mut Transform, &mut Sprite, &mut Anchor), With<Shadow>>,
) {
    for (owner, mut transform, mut sprite, mut anchor) in &mut shadows {
        if let Ok((parent, position, kind, is_riding)) = owners.get(owner.parent()) {
            let is_high = position.is_some_and(|at| map.height(at.0) > 0.0);
            transform.translation.z = if is_high {
                -0.03
            } else {
                LAYER_SHADOW - parent.translation.z
            };
            if kind == Some(&ActorKind::Player) {
                let frame = if is_riding {
                    &frames::SHADOW_LARGE[0][0]
                } else {
                    &frames::SHADOW_SMALL[0][0]
                };
                set_frame(&mut sprite, &mut anchor, frame, false);
            }
        }
    }
}

/// The weapon is a second sprite with the same frames as the body. In the saddle
/// it is put away.
pub(super) fn show_weapon(
    owners: Query<(&Visual, &Sprite, &Held), (Without<WeaponSprite>, Without<Riding>)>,
    mut weapons: Query<(&ChildOf, &mut Sprite, &mut Anchor, &mut Visibility), With<WeaponSprite>>,
) {
    for (owner, mut sprite, mut anchor, mut visibility) in &mut weapons {
        let owner = owners.get(owner.parent()).ok();
        let Some((visual, body, strip)) = owner.and_then(|(visual, body, held)| {
            let strip = held.0.and_then(frames::weapon)?;
            Some((visual, body, strip))
        }) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        let (view, flip_x) = view(visual.sector);
        let frame = &strip[view * VIEW + visual.frame];
        set_frame(&mut sprite, &mut anchor, frame, flip_x);
        set_color(&mut sprite, body.color);
    }
}

type Wounded = (
    &'static Health,
    Option<&'static Riding>,
    &'static ActorKind,
    Has<Dead>,
    &'static Children,
);

pub(super) fn update_bars(
    owners: Query<Wounded>,
    mut bars: Query<(&Bar, &mut Transform, &mut Visibility, &Children)>,
    mut fills: Query<&mut Sprite, With<BarFill>>,
) {
    for (own, riding, kind, dead, parts) in &owners {
        for part in parts {
            let Ok((bar, mut transform, mut visibility, inner)) = bars.get_mut(*part) else {
                continue;
            };
            // The one of the animal lies under the one of its rider.
            let (health, rise) = match (bar, riding) {
                (Bar::Own, None) => (Some(own), 5.0),
                (Bar::Own, Some(_)) => (Some(own), 10.0),
                (Bar::Animal, riding) => (riding.map(|riding| &riding.health), 5.0),
            };
            let health = health.filter(|health| !dead && health.current < health.max);
            visibility.set_if_neq(shown(health.is_some()));
            let Some(health) = health else {
                continue;
            };
            set_rise(&mut transform, height(*kind, riding.is_some()) + rise);
            for fill in inner {
                if let Ok(mut sprite) = fills.get_mut(*fill) {
                    let width = (health.fraction() * BAR_WIDTH).ceil();
                    let size = Some(Vec2::new(width, 2.0));
                    if sprite.custom_size != size {
                        sprite.custom_size = size;
                    }
                }
            }
        }
    }
}

fn shown(is_shown: bool) -> Visibility {
    if is_shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}

/// Moves something over a head that is higher in the saddle.
fn set_rise(transform: &mut Mut<Transform>, rise: f32) {
    if transform.translation.y != rise {
        transform.translation.y = rise;
    }
}

type StarParts = (
    &'static ChildOf,
    &'static mut Transform,
    &'static mut Visibility,
    &'static mut Sprite,
    &'static mut Anchor,
);

pub(super) fn update_stars(
    time: Res<Time>,
    owners: Query<(&Statuses, &ActorKind, Has<Riding>, Has<Dead>)>,
    mut stars: Query<StarParts, With<Stars>>,
) {
    let index = (time.elapsed_secs() * 8.0) as usize % 4;
    for (owner, mut transform, mut visibility, mut sprite, mut anchor) in &mut stars {
        let stunned = owners
            .get(owner.parent())
            .ok()
            .filter(|(statuses, _, _, dead)| statuses.is_stunned() && !dead);
        visibility.set_if_neq(shown(stunned.is_some()));
        if let Some((_, kind, is_riding, _)) = stunned {
            set_rise(&mut transform, height(*kind, is_riding) + 2.0);
        }
        set_frame(&mut sprite, &mut anchor, &frames::STARS[0][index], false);
    }
}

/// Row of [`frames::AURAS`] for what a character is going through.
fn aura(statuses: &Statuses) -> Option<usize> {
    const STONE: usize = 1;
    const RAGE: usize = 2;
    const FROST: usize = 3;
    const DARK: usize = 4;
    statuses.iter().find_map(|status| {
        let def = status.def;
        if def.taken < 0.0 {
            Some(STONE)
        } else if def.dealt > 0.0 || def.speed > 0.0 {
            Some(RAGE)
        } else if def.speed < 0.0 {
            Some(FROST)
        } else if def.taken > 0.0 {
            Some(DARK)
        } else {
            None
        }
    })
}

pub(super) fn update_auras(
    time: Res<Time>,
    owners: Query<(&Statuses, Has<Dead>)>,
    mut auras: Query<(&ChildOf, &mut Visibility, &mut Sprite, &mut Anchor), With<Aura>>,
) {
    let index = (time.elapsed_secs() * 10.0) as usize % 6;
    for (owner, mut visibility, mut sprite, mut anchor) in &mut auras {
        let row = owners
            .get(owner.parent())
            .ok()
            .filter(|(_, dead)| !dead)
            .and_then(|(statuses, _)| aura(statuses));
        visibility.set_if_neq(shown(row.is_some()));
        if let Some(row) = row {
            set_frame(&mut sprite, &mut anchor, &frames::AURAS[row][index], false);
        }
    }
}
