//! What follows a character: shadow, weapon, health, stars and glow.

use bevy::{prelude::*, sprite::Anchor};
use drago_rules::gathering::Gathering;

use super::{
    Aura, BAR_WIDTH, Bar, BarFill, RuneSigil, Shadow, Stars, WeaponSprite, animate::Visual,
    clips::VIEW, height, look, view,
};
use crate::{
    actors::{ActorKind, Position},
    combat::{
        damage::{Dead, Health},
        status::Statuses,
    },
    dungeons::masquerade::Guise,
    items::inventory::{Held, Worn},
    mounts::Riding,
    render::{
        atlas::{Atlas, Sheet, rune_color, rune_icon, set_color, set_frame},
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

type Armed = (
    &'static Visual,
    &'static Sprite,
    &'static Held,
    Option<&'static Gathering>,
);

/// The weapon is a second sprite with the same frames as the body. In the saddle
/// it is put away. Who gathers holds the tool in its place, or nothing.
pub(super) fn show_weapon(
    owners: Query<Armed, (Without<WeaponSprite>, Without<Riding>)>,
    mut weapons: Query<(&ChildOf, &mut Sprite, &mut Anchor, &mut Visibility), With<WeaponSprite>>,
) {
    for (owner, mut sprite, mut anchor, mut visibility) in &mut weapons {
        let owner = owners.get(owner.parent()).ok();
        let Some((visual, body, strip)) = owner.and_then(|(visual, body, held, gathering)| {
            let in_hand = gathering.map_or(held.0, |gathering| gathering.tool);
            let strip = in_hand.and_then(frames::weapon)?;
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

type Engraved = (&'static Visual, &'static Held, &'static Worn);

/// Where the sigil sits, beside the hand that holds the weapon.
const SIGIL_AT: Vec2 = Vec2::new(9.0, 12.0);

/// A weapon with a rune takes its colour and carries its sigil, for all to see.
/// Who gathers holds a tool instead, and the sigil goes away with the weapon.
pub(super) fn show_rune(
    owners: Query<Engraved, (Without<Riding>, Without<Gathering>)>,
    mut weapons: Query<(&ChildOf, &mut Sprite), With<WeaponSprite>>,
    mut sigils: Query<
        (
            &ChildOf,
            &mut Sprite,
            &mut Anchor,
            &mut Transform,
            &mut Visibility,
        ),
        (With<RuneSigil>, Without<WeaponSprite>),
    >,
) {
    let engraved = |owner: Entity| {
        let (visual, held, worn) = owners.get(owner).ok()?;
        let held = held.0.filter(|id| id.is_runic())?;
        let piece = worn.0.iter().find(|piece| piece.id == held)?;
        // A broken rune does not light the weapon any more.
        let rune = piece.rune.filter(|_| !piece.is_rune_broken);
        rune.map(|rune| (visual, rune))
    };
    // The weapon has just taken the colour of the body, so this only adds to it.
    for (owner, mut sprite) in &mut weapons {
        if let Some((_, rune)) = engraved(owner.parent()) {
            let tinted = tint(sprite.color, rune_color(rune));
            set_color(&mut sprite, tinted);
        }
    }
    for (owner, mut sprite, mut anchor, mut transform, mut visibility) in &mut sigils {
        let Some((visual, rune)) = engraved(owner.parent()) else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        visibility.set_if_neq(Visibility::Inherited);
        set_frame(&mut sprite, &mut anchor, rune_icon(rune), false);
        let side = if view(visual.sector).1 { -1.0 } else { 1.0 };
        let at = vec3(SIGIL_AT.x * side, SIGIL_AT.y, transform.translation.z);
        if transform.translation != at {
            transform.translation = at;
        }
    }
}

/// Halfway from the colour of the body to the one of the rune, keeping how much
/// of the body shows.
fn tint(body: Color, rune: Color) -> Color {
    let (body, rune) = (body.to_srgba(), rune.to_srgba());
    let half = |channel: f32| (1.0 + channel) / 2.0;
    Color::srgba(
        body.red * half(rune.red),
        body.green * half(rune.green),
        body.blue * half(rune.blue),
        body.alpha,
    )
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
                Transform::from_xyz(0.0, height(*kind, false) + 26.0, 0.05),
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

type Wounded = (
    &'static Health,
    Option<&'static Riding>,
    &'static Statuses,
    (&'static ActorKind, Option<&'static Guise>),
    Has<Dead>,
    &'static Children,
);

type Fill = (&'static mut Sprite, &'static mut Transform, Has<ShieldFill>);

pub(super) fn update_bars(
    owners: Query<Wounded>,
    mut bars: Query<(&Bar, &mut Transform, &mut Visibility, &Children), Without<BarFill>>,
    mut fills: Query<Fill, With<BarFill>>,
) {
    for (own, riding, statuses, (kind, guise), dead, parts) in &owners {
        let kind = look(*kind, guise);
        for part in parts {
            let Ok((bar, mut transform, mut visibility, inner)) = bars.get_mut(*part) else {
                continue;
            };
            // The one of the animal lies under the one of its rider, and has the
            // shield, which is what blows meet first.
            let (health, shield, rise) = match (bar, riding) {
                (Bar::Own, None) => (Some(own), statuses.shield(), 5.0),
                (Bar::Own, Some(_)) => (Some(own), 0.0, 10.0),
                (Bar::Animal, riding) => {
                    let health = riding.map(|riding| &riding.health);
                    (health, statuses.shield(), 5.0)
                }
            };
            let health =
                health.filter(|health| !dead && (health.current < health.max || shield > 0.0));
            visibility.set_if_neq(shown(health.is_some()));
            let Some(health) = health else {
                continue;
            };
            set_rise(&mut transform, height(kind, riding.is_some()) + rise);
            let (life, white) = widths(health, shield);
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
    mut signs: Query<(&ChildOf, &Sign, &mut Visibility, &mut Transform), Without<Stars>>,
) {
    let index = (time.elapsed_secs() * 8.0) as usize % 4;
    for (owner, mut transform, mut visibility, mut sprite, mut anchor) in &mut stars {
        let Ok((statuses, kind, is_riding, dead)) = owners.get(owner.parent()) else {
            continue;
        };
        let is_shown = statuses.is_stunned() && !dead;
        visibility.set_if_neq(shown(is_shown));
        if is_shown {
            set_rise(&mut transform, height(*kind, is_riding) + 26.0);
            set_frame(&mut sprite, &mut anchor, &frames::STARS[0][index], false);
        }
    }
    for (owner, sign, mut visibility, mut transform) in &mut signs {
        let Ok((statuses, kind, is_riding, dead)) = owners.get(owner.parent()) else {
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
            transform.translation.y = height(*kind, is_riding) + lift;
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
        // A buff that slows down is heavy armor, not frost.
        let is_heavy = !def.is_debuff && def.speed < 0.0;
        if is_heavy
            || def.taken < 0.0
            || def.physical_defence > 0.0
            || def.magic_defence > 0.0
            || def.reflect > 0.0
        {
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
