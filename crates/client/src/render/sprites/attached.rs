//! What follows a character: shadow, weapon and health.

use bevy::{prelude::*, sprite::Anchor};
use drago_rules::gathering::Gathering;

use super::{
    BAR_HEIGHT, BAR_WIDTH, Bar, BarFill, Shadow, WeaponSprite, animate::Visual, clips::VIEW,
    height, look, view,
};
use crate::{
    actors::{ActorKind, Allegiance, Position, Stance},
    combat::{
        damage::{Dead, Health},
        status::Statuses,
    },
    dungeons::masquerade::Guise,
    items::{
        catalog::ItemId,
        inventory::{Held, Worn},
    },
    mounts::Riding,
    online::LocalPlayer,
    render::{
        atlas::{rune_color, set_color, set_frame},
        frames,
        names::{OWN_BAR, bar_color},
        scene::people::Solid,
    },
    siege::{Striking, StructureRef},
    world::{grid::Map, iso::LAYER_SHADOW},
};

type ShadowOwner = (
    &'static Transform,
    Option<&'static Position>,
    Option<&'static ActorKind>,
    Has<Riding>,
    Has<Solid>,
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
        if let Ok((parent, position, kind, is_riding, is_solid)) = owners.get(owner.parent()) {
            // A body in the scene has a true one.
            let alpha = if is_solid { 0.0 } else { 1.0 };
            set_color(&mut sprite, Color::WHITE.with_alpha(alpha));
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
    Option<&'static Striking>,
);

/// The weapon is a second sprite with the same frames as the body. In the saddle
/// it is put away. Who gathers holds the tool in its place, or nothing, and so
/// does who strikes a structure.
pub(super) fn show_weapon(
    owners: Query<Armed, (Without<WeaponSprite>, Without<Riding>)>,
    mut weapons: Query<(&ChildOf, &mut Sprite, &mut Anchor, &mut Visibility), With<WeaponSprite>>,
) {
    for (owner, mut sprite, mut anchor, mut visibility) in &mut weapons {
        let owner = owners.get(owner.parent()).ok();
        let Some((visual, body, strip)) =
            owner.and_then(|(visual, body, held, gathering, blow)| {
                // The tier of the tool of the others is not told: the first will do.
                let tool = blow.map(|blow| match blow.target {
                    StructureRef::Piece(_) => ItemId::Mallet,
                    StructureRef::Core => ItemId::Pickaxe,
                });
                let in_hand = tool.or_else(|| gathering.map_or(held.0, |gathering| gathering.tool));
                let strip = in_hand.and_then(frames::weapon)?;
                Some((visual, body, strip))
            })
        else {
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

type Engraved = (&'static Held, &'static Worn);

/// A weapon with a rune takes its colour, for all to see. Who gathers holds a
/// tool instead.
pub(super) fn show_rune(
    owners: Query<Engraved, (Without<Riding>, Without<Gathering>, Without<Striking>)>,
    mut weapons: Query<(&ChildOf, &mut Sprite), With<WeaponSprite>>,
) {
    let engraved = |owner: Entity| {
        let (held, worn) = owners.get(owner).ok()?;
        let held = held.0.filter(|id| id.is_runic())?;
        let piece = worn.0.iter().find(|piece| piece.id == held)?;
        // A broken rune does not light the weapon any more.
        piece.rune.filter(|_| !piece.is_rune_broken)
    };
    // The weapon has just taken the colour of the body, so this only adds to it.
    for (owner, mut sprite) in &mut weapons {
        if let Some(rune) = engraved(owner.parent()) {
            let tinted = tint(sprite.color, rune_color(rune));
            set_color(&mut sprite, tinted);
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

/// The white part of a new bar, for the shield.
pub(super) fn fill_bars(mut commands: Commands, bars: Query<Entity, Added<Bar>>) {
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
    Entity,
    &'static Health,
    Option<&'static Riding>,
    &'static Statuses,
    (&'static ActorKind, Option<&'static Guise>),
    Has<Dead>,
    &'static Children,
);

type Fill = (&'static mut Sprite, &'static mut Transform, Has<ShieldFill>);

pub(super) fn update_bars(
    me: Query<Entity, With<LocalPlayer>>,
    stances: Query<Allegiance>,
    owners: Query<Wounded>,
    mut bars: Query<(&Bar, &mut Transform, &mut Visibility, &Children), Without<BarFill>>,
    mut fills: Query<Fill, With<BarFill>>,
) {
    let me = me.single().ok();
    let my_stance = me.and_then(|me| stances.get(me).ok()).map(Stance::from);
    for (owner, own, riding, statuses, (kind, guise), dead, parts) in &owners {
        let kind = look(*kind, guise);
        let side_color = || {
            if me == Some(owner) {
                return OWN_BAR;
            }
            stances.get(owner).map_or(OWN_BAR, |stance| {
                bar_color(my_stance, stance.into(), guise.is_some())
            })
        };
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
                    let size = Some(Vec2::new(width, BAR_HEIGHT));
                    if sprite.custom_size != size {
                        sprite.custom_size = size;
                    }
                    if *bar == Bar::Own && !shield {
                        set_color(&mut sprite, side_color());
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

/// Colour on the ground around who is going through something.
pub(crate) fn aura_color(statuses: &Statuses) -> Option<LinearRgba> {
    const STONE: LinearRgba = LinearRgba::new(0.85, 0.62, 0.32, 1.0);
    const RAGE: LinearRgba = LinearRgba::new(1.0, 0.3, 0.08, 1.0);
    const FROST: LinearRgba = LinearRgba::new(0.2, 0.65, 1.0, 1.0);
    const DARK: LinearRgba = LinearRgba::new(0.5, 0.1, 0.85, 1.0);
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
