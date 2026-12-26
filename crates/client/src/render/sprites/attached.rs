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
    render::{
        atlas::{Atlas, Sheet, set_color, set_frame},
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

#[derive(Component)]
pub(super) struct ShieldFill;

#[derive(Component)]
pub(super) struct Sign(usize);

pub(super) fn add_details(
    mut commands: Commands,
    bars: Query<Entity, Added<Bar>>,
    actors: Query<(Entity, &ActorKind), Added<Visual>>,
    atlas: Res<Atlas>,
) {
    for bar in &bars {
        commands.entity(bar).with_child((
            BarFill,
            ShieldFill,
            Sprite {
                color: Color::WHITE,
                custom_size: Some(Vec2::ZERO),
                ..default()
            },
            Anchor::CENTER_LEFT,
            Transform::from_xyz(0.0, 0.0, 0.01),
        ));
    }

    for (actor, kind) in &actors {
        for (index, sign) in frames::CONTROL_SIGNS.iter().enumerate() {
            commands.entity(actor).with_child((
                Sign(index),
                Visibility::Hidden,
                atlas.sprite(Sheet::Effects, &sign[0]),
                Transform::from_xyz(0.0, height(*kind) + 26.0, 0.05),
            ));
        }
    }
}

pub(super) fn widths(health: &Health, shield: f32) -> (f32, f32) {
    let scale = BAR_WIDTH / health.max.max(health.current + shield);
    let white = (shield * scale).ceil().min(BAR_WIDTH);
    let life = (health.current * scale)
        .ceil()
        .clamp(0.0, BAR_WIDTH - white);
    (life, white)
}

pub(super) fn update_bars(
    owners: Query<(&Health, &Statuses, Has<Dead>, &Children)>,
    mut bars: Query<(&mut Visibility, &Children), With<Bar>>,
    mut fills: Query<(&mut Sprite, &mut Transform, Has<ShieldFill>), With<BarFill>>,
) {
    for (health, statuses, dead, parts) in &owners {
        for part in parts {
            let Ok((mut visibility, inner)) = bars.get_mut(*part) else {
                continue;
            };
            let (life, white) = widths(health, statuses.shield());
            let is_shown = !dead && (health.current < health.max || white > 0.0);
            visibility.set_if_neq(shown(is_shown));
            for fill in inner {
                if let Ok((mut sprite, mut transform, shield)) = fills.get_mut(*fill) {
                    let width = if shield { white } else { life };
                    let x = if shield { life } else { 0.0 } - BAR_WIDTH / 2.0;
                    if transform.translation.x != x {
                        transform.translation.x = x;
                    }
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
    owners: Query<(&Statuses, &ActorKind, Has<Dead>)>,
    mut stars: Query<
        (
            &ChildOf,
            &mut Visibility,
            &mut Sprite,
            &mut Anchor,
            &mut Transform,
        ),
        With<Stars>,
    >,
    mut signs: Query<(&ChildOf, &Sign, &mut Visibility, &mut Transform), Without<Stars>>,
) {
    let index = (time.elapsed_secs() * 8.0) as usize % 4;
    for (owner, mut visibility, mut sprite, mut anchor, mut transform) in &mut stars {
        let Ok((statuses, kind, dead)) = owners.get(owner.parent()) else {
            continue;
        };
        let is_shown = statuses.is_stunned() && !dead;
        visibility.set_if_neq(shown(is_shown));
        if is_shown {
            transform.translation.y = height(*kind) + 26.0;
            set_frame(&mut sprite, &mut anchor, &frames::STARS[0][index], false);
        }
    }
    for (owner, sign, mut visibility, mut transform) in &mut signs {
        let Ok((statuses, kind, dead)) = owners.get(owner.parent()) else {
            continue;
        };
        let active = [
            statuses.is_rooted(),
            statuses.is_silenced(),
            // The author of a taunt is not replicated.
            statuses.iter().any(|status| status.def.taunt),
        ];
        let visible = !dead && active[sign.0];
        visibility.set_if_neq(shown(visible));
        if visible {
            let count = active.iter().filter(|&&on| on).count();
            let slot = active[..sign.0].iter().filter(|&&on| on).count();
            transform.translation.x = slot as f32 * 12.0 - (count - 1) as f32 * 6.0;
            let lift = if statuses.is_stunned() { 38.0 } else { 26.0 };
            transform.translation.y = height(*kind) + lift;
        }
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
        if def.taken < 0.0 || def.physical_defence > 0.0 || def.magic_defence > 0.0 {
            Some(STONE)
        } else if def.dealt > 0.0 || def.speed > 0.0 || def.attack_speed > 0.0 {
            Some(RAGE)
        } else if def.speed < 0.0 {
            Some(FROST)
        } else if def.taken > 0.0 || def.physical_defence < 0.0 || def.magic_defence < 0.0 {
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
