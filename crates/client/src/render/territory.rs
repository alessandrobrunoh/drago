//! The territory that sides fight for, over the ground: its core, the health of
//! what is struck, who is claiming it and what a click would do. The walls are
//! tiles of the map, drawn with the rest of the ground.

use bevy::{platform::collections::HashMap, prelude::*, sprite::Anchor};

use super::{
    DrawSet, Drawn, Zoom,
    atlas::{Atlas, Sheet, set_color, set_frame},
    cover::Cover,
    frames, names,
    scene::props::{self, Flat, Look, Statue},
    snapped,
    sprites::height,
    standing,
};
use crate::{
    actors::ActorKind,
    combat::damage::Dead,
    input::{Building, Deed, Pointer, SiegeSpot},
    online::LocalPlayer,
    siege::{Claiming, Phase, Plot, SideId, SlotKind, StructureRef, Territory},
    state::AppState,
    ui::{GOLD, GREEN, INK, RED, TEXT},
    world::{
        grid::{Map, Prop, tile_center},
        iso::LAYER_LABEL,
        territory::CORE_HEALTH,
    },
};

/// Pixels of a full bar.
const WIDTH: f32 = 26.0;
/// Pixels from the ground to the bar of a piece and of the core.
const PIECE_RISE: f32 = 40.0;
const CORE_RISE: f32 = 70.0;
/// The crystal of the core is drawn twice as large as that of a rock.
const CORE_SCALE: f32 = 2.0;
const LINE: f32 = 11.0;

/// The color of a side, on the ground and in what is written.
pub fn side_color(side: SideId) -> Color {
    match side {
        SideId::Wolves => Color::srgb_u8(146, 206, 255),
        SideId::Ravens => Color::srgb_u8(255, 158, 86),
    }
}

/// Middle of a structure, on the ground.
fn middle(plot: Plot, target: StructureRef) -> Vec2 {
    let StructureRef::Piece(slot) = target else {
        return plot.center;
    };
    let tiles: Vec<Vec2> = plot.tiles(usize::from(slot)).map(tile_center).collect();
    tiles.iter().sum::<Vec2>() / tiles.len().max(1) as f32
}

#[derive(Component)]
struct CoreCrystal;

#[derive(Component)]
struct CoreModel;

/// What a bar tells.
#[derive(Component, Clone, Copy, PartialEq, Eq, Hash)]
enum Meter {
    Piece(u8),
    Core,
    Claim(Entity),
}

/// The part of a bar that is full.
#[derive(Component)]
struct Fill;

#[derive(Component, Clone, PartialEq)]
struct SiegeLabel {
    target: StructureRef,
    title: String,
    /// What a click does, or in red why it cannot.
    hint: Option<(String, bool)>,
}

pub(super) struct TerritoryPlugin;

impl Plugin for TerritoryPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (show_core, show_meters, show_label).in_set(DrawSet::Effects),
        );
    }
}

/// Whole and white when it can be struck, tinted while protected, dark and
/// small once broken.
fn show_core(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    territory: Res<Territory>,
    mut cores: Query<(&mut Sprite, &mut Anchor, &mut Transform, &mut Cover), With<CoreCrystal>>,
    mut model: Query<&mut Look, With<CoreModel>>,
) {
    let Some(plot) = map.plot else {
        return;
    };
    let is_broken = territory.core <= 0.0;
    let frame = &frames::PROPS[Prop::Crystal as usize][if is_broken { 3 } else { 2 }];
    let (color, scale) = if is_broken {
        (Color::srgb(0.38, 0.32, 0.42), 1.0)
    } else if matches!(territory.phase, Phase::Decisive { .. }) {
        (Color::WHITE, CORE_SCALE)
    } else {
        (Color::srgb(0.62, 0.8, 1.0), CORE_SCALE)
    };
    let mut place = standing(&map, plot.center);
    place.scale = Vec3::new(scale, scale, 1.0);
    let at = place.translation.truncate();
    let bounds = frame.bounds(Vec2::ZERO);
    let bounds = Rect::from_corners(at + bounds.min * scale, at + bounds.max * scale);

    // It fades while nobody can strike it, and loses all its colour once broken.
    let pale = if is_broken {
        1.0
    } else if color == Color::WHITE {
        0.0
    } else {
        0.45
    };
    if let Ok(mut look) = model.single_mut() {
        if look.0.pale != pale {
            look.0.pale = pale;
        }
    } else {
        commands.spawn((
            CoreModel,
            Statue("core"),
            props::facing(&map, plot.center, false),
            DespawnOnExit(AppState::Playing),
        ));
    }

    let Ok((mut sprite, mut anchor, mut transform, mut cover)) = cores.single_mut() else {
        let (mut sprite, anchor) = atlas.sprite(Sheet::Environment, frame);
        sprite.color = color;
        commands.spawn((
            CoreCrystal,
            Flat("core"),
            sprite,
            anchor,
            place,
            Cover {
                bounds,
                depth: place.translation.z,
            },
            DespawnOnExit(AppState::Playing),
        ));
        return;
    };
    set_frame(&mut sprite, &mut anchor, frame, false);
    // What hides somebody is transparent: that is not for here to change.
    let alpha = sprite.color.alpha();
    set_color(&mut sprite, color.with_alpha(alpha));
    transform.set_if_neq(place);
    cover.bounds = bounds;
}

/// Health of the pieces that were struck, that of the core in the decisive
/// round, and how far each claim has got.
fn show_meters(
    mut commands: Commands,
    map: Res<Map>,
    territory: Res<Territory>,
    claimants: Query<(Entity, &Claiming, &Drawn, Has<LocalPlayer>), Without<Dead>>,
    mut meters: Query<(Entity, &Meter, &mut Transform, &Children)>,
    mut fills: Query<&mut Sprite, With<Fill>>,
) {
    let mut wanted: HashMap<Meter, (Vec2, f32, Color)> = HashMap::default();
    if let Some(plot) = map.plot {
        for (index, slot) in Plot::slots().iter().enumerate() {
            let Some(health) = territory.pieces[index] else {
                continue;
            };
            let full = slot.kind.health();
            if health < full {
                let target = StructureRef::Piece(index as u8);
                let place = snapped(&map, middle(plot, target)) + Vec2::new(0.0, PIECE_RISE);
                wanted.insert(Meter::Piece(index as u8), (place, health / full, GREEN));
            }
        }
        if matches!(territory.phase, Phase::Decisive { .. }) && territory.core > 0.0 {
            let place = snapped(&map, plot.center) + Vec2::new(0.0, CORE_RISE);
            let part = territory.core / CORE_HEALTH;
            wanted.insert(Meter::Core, (place, part, RED));
        }
    }
    for (entity, claiming, drawn, is_me) in &claimants {
        // Over the name, which one does not have over one's own head: higher
        // there, the panel would cover the bar.
        let over = if is_me { 6.0 } else { 36.0 };
        let rise = height(ActorKind::Player, false) + over;
        let place = snapped(&map, drawn.0) + Vec2::new(0.0, rise);
        wanted.insert(Meter::Claim(entity), (place, claiming.progress(), GOLD));
    }

    for (entity, meter, mut transform, parts) in &mut meters {
        let Some((place, part, _)) = wanted.remove(meter) else {
            commands.entity(entity).despawn();
            continue;
        };
        transform.set_if_neq(Transform::from_translation(place.extend(LAYER_LABEL)));
        for child in parts {
            if let Ok(mut fill) = fills.get_mut(*child) {
                let size = Some(size(part));
                if fill.custom_size != size {
                    fill.custom_size = size;
                }
            }
        }
    }
    for (meter, (place, part, color)) in wanted {
        commands.spawn((
            meter,
            Sprite::from_color(INK, Vec2::new(WIDTH + 2.0, 4.0)),
            Transform::from_translation(place.extend(LAYER_LABEL)),
            DespawnOnExit(AppState::Playing),
            children![(
                Fill,
                Sprite::from_color(color, size(part)),
                Anchor::CENTER_LEFT,
                Transform::from_xyz(-WIDTH / 2.0, 0.0, 0.01),
            )],
        ));
    }
}

/// Whole pixels, like the rest of the picture.
fn size(part: f32) -> Vec2 {
    Vec2::new((WIDTH * part.clamp(0.0, 1.0)).round(), 2.0)
}

/// What is under the mouse, and what a click would do there.
fn show_label(
    mut commands: Commands,
    map: Res<Map>,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    pointer: Res<Pointer>,
    building: Res<Building>,
    territory: Res<Territory>,
    drawn: Query<(Entity, &SiegeLabel)>,
) {
    // The panel already speaks of the slot it asks about.
    let asked = building.0.map(StructureRef::Piece);
    let spot = pointer.siege.filter(|spot| {
        !pointer.is_on_interface
            && pointer.enemy.is_none()
            && pointer.character.is_none()
            && asked != Some(spot.target)
    });
    let wanted = spot.map(|spot| label_of(spot, &territory));
    let mut is_there = false;
    for (entity, label) in &drawn {
        if !zoom.is_changed() && wanted.as_ref() == Some(label) {
            is_there = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let (Some(label), Some(plot)) = (wanted.filter(|_| !is_there), map.plot) else {
        return;
    };
    let rise = match label.target {
        StructureRef::Core => CORE_RISE + 8.0,
        StructureRef::Piece(slot) if territory.pieces[usize::from(slot)].is_some() => {
            PIECE_RISE + 8.0
        }
        StructureRef::Piece(_) => 14.0,
    };
    let place = snapped(&map, middle(plot, label.target));
    let title = label.title.clone();
    let hint = label.hint.clone();
    commands
        .spawn((
            label,
            Transform::from_translation(place.extend(LAYER_LABEL)),
            Visibility::default(),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|lines| {
            lines.spawn(names::line(&atlas, &zoom, &title, TEXT, rise + LINE));
            if let Some((hint, is_refusal)) = hint {
                let color = if is_refusal { RED.lighter(0.15) } else { GOLD };
                lines.spawn(names::line(&atlas, &zoom, &hint, color, rise));
            }
        });
}

fn label_of(spot: SiegeSpot, territory: &Territory) -> SiegeLabel {
    let title = match spot.target {
        StructureRef::Core => format!("Nucleo {:.0}/{CORE_HEALTH:.0}", territory.core),
        StructureRef::Piece(slot) => {
            let index = usize::from(slot);
            let kind = Plot::slots()[index].kind;
            let name = match kind {
                SlotKind::Wall => "Muro",
                SlotKind::Gate => "Cancello",
            };
            match territory.pieces[index] {
                Some(health) => format!("{name} {health:.0}/{:.0}", kind.health()),
                None => format!("Posto per un {}", name.to_lowercase()),
            }
        }
    };
    let hint = match spot.deed {
        Ok(Deed::Build(kind)) => {
            let (material, count) = kind.cost();
            let name = material.def().name;
            Some((format!("Clic per costruire: {count} {name}"), false))
        }
        Ok(Deed::Strike) => Some(("Clic per colpire".to_owned(), false)),
        Ok(Deed::Pass) => Some(("Clic per attraversare".to_owned(), false)),
        Ok(Deed::Claim) => Some(("Clic per rivendicare".to_owned(), false)),
        Ok(Deed::Nothing) => None,
        Err(reason) => Some((reason.to_owned(), true)),
    };
    SiegeLabel {
        target: spot.target,
        title,
        hint,
    }
}
