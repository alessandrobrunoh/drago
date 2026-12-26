//! What follows a character: shadow, weapon, health, stars and glow.

use bevy::{prelude::*, sprite::Anchor};

use super::{
    Aura, BAR_WIDTH, Bar, BarFill, Shadow, Stars, WeaponSprite, animate::Visual, clips::VIEW, view,
};
use crate::{
    actors::Position,
    combat::{
        damage::{Dead, Health},
        status::Statuses,
    },
    items::inventory::Held,
    render::{
        atlas::{set_color, set_frame},
        frames,
    },
    world::{grid::Map, iso::LAYER_SHADOW},
};

/// Shadows lie under everything, whatever the depth of their owner. On high
/// ground they stay close to it, or the edge would cover them.
pub(super) fn place_shadows(
    map: Res<Map>,
    owners: Query<(&Transform, Option<&Position>), Without<Shadow>>,
    mut shadows: Query<(&ChildOf, &mut Transform), With<Shadow>>,
) {
    for (owner, mut transform) in &mut shadows {
        if let Ok((parent, position)) = owners.get(owner.parent()) {
            let is_high = position.is_some_and(|at| map.height(at.0) > 0.0);
            transform.translation.z = if is_high {
                -0.03
            } else {
                LAYER_SHADOW - parent.translation.z
            };
        }
    }
}

/// The weapon is a second sprite with the same frames as the body.
pub(super) fn show_weapon(
    owners: Query<(&Visual, &Sprite, &Held), Without<WeaponSprite>>,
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

pub(super) fn update_bars(
    owners: Query<(&Health, Has<Dead>, &Children)>,
    mut bars: Query<(&mut Visibility, &Children), With<Bar>>,
    mut fills: Query<&mut Sprite, With<BarFill>>,
) {
    for (health, dead, parts) in &owners {
        for part in parts {
            let Ok((mut visibility, inner)) = bars.get_mut(*part) else {
                continue;
            };
            let is_shown = !dead && health.current < health.max;
            visibility.set_if_neq(shown(is_shown));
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

pub(super) fn update_stars(
    time: Res<Time>,
    owners: Query<(&Statuses, Has<Dead>)>,
    mut stars: Query<(&ChildOf, &mut Visibility, &mut Sprite, &mut Anchor), With<Stars>>,
) {
    let index = (time.elapsed_secs() * 8.0) as usize % 4;
    for (owner, mut visibility, mut sprite, mut anchor) in &mut stars {
        let is_shown = owners
            .get(owner.parent())
            .is_ok_and(|(statuses, dead)| statuses.is_stunned() && !dead);
        visibility.set_if_neq(shown(is_shown));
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
