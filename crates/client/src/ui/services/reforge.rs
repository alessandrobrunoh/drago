//! The short scene of a changed rune: the old one crumbles, the new one slides
//! into the weapon, and a flash of its color crosses the window.

use bevy::prelude::*;

use crate::{
    items::{
        catalog::{NpcService, Rune},
        crafting::AtCrafter,
        inventory::{Inventory, Item, Place},
    },
    online::LocalPlayer,
    render::atlas::{Atlas, Sheet, item_icon, rune_color, rune_icon},
    state::AppState,
    ui::MUTED,
};

/// Seconds of the whole scene, and of the old rune crumbling.
const LENGTH: f32 = 1.2;
const CRUMBLE: f32 = 0.4;
/// Pixels of the stage, and of the pictures on it.
const STAGE: f32 = 220.0;
const WEAPON: f32 = 80.0;
const RUNE: f32 = 56.0;
/// How far from the middle the new rune comes from.
const SLIDE: f32 = 82.0;

/// The scene that is playing, with its age.
#[derive(Component, Default)]
pub(super) struct Reforge(f32);

/// What moves in the scene.
#[derive(Component, Clone, Copy)]
pub(super) enum ReforgePart {
    Old,
    New,
    Flash,
    /// A piece of the old rune, with the direction it flies to.
    Shard(Vec2),
}

/// Starts the scene when a rune of a weapon changed in front of who changes them.
pub(super) fn watch(
    mut commands: Commands,
    atlas: Res<Atlas>,
    player: Single<(Ref<Inventory>, Option<&AtCrafter>), With<LocalPlayer>>,
    mut before: Local<Vec<(Place, Item)>>,
) {
    let (inventory, crafter) = player.into_inner();
    let is_there = crafter.is_some_and(|at| at.0.def().service == Some(NpcService::ChangesRunes));
    if !is_there {
        before.clear();
        return;
    }
    if !inventory.is_changed() && !before.is_empty() {
        return;
    }
    let now: Vec<(Place, Item)> = inventory
        .items()
        .filter(|(_, item)| item.id.is_runic() && item.rune.is_some())
        .collect();
    let changed = now.iter().find_map(|(place, item)| {
        let (_, old) = before
            .iter()
            .find(|(other, old)| other == place && old.id == item.id)?;
        // A broken rune can be changed for one of the same kind.
        let is_new = old.rune != item.rune || (old.rune_broken && !item.rune_broken);
        is_new.then_some((old.rune?, item.rune?, *item))
    });
    *before = now;
    if let Some((old, new, weapon)) = changed {
        play(&mut commands, &atlas, old, new, weapon);
    }
}

fn play(commands: &mut Commands, atlas: &Atlas, old: Rune, new: Rune, weapon: Item) {
    let picture = |size: f32| Node {
        position_type: PositionType::Absolute,
        width: px(size),
        height: px(size),
        ..place(Vec2::ZERO, size)
    };
    let round = |size: f32| Node {
        border_radius: BorderRadius::MAX,
        ..picture(size)
    };
    commands
        .spawn((
            Reforge::default(),
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(30),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    Node {
                        width: px(STAGE),
                        height: px(STAGE),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|stage| {
                    stage.spawn((
                        ReforgePart::Flash,
                        round(STAGE),
                        BackgroundColor(rune_color(new).with_alpha(0.0)),
                        Pickable::IGNORE,
                    ));
                    stage.spawn((
                        picture(WEAPON),
                        atlas.picture(Sheet::Icons, item_icon(weapon.id)),
                        Pickable::IGNORE,
                    ));
                    stage.spawn((
                        ReforgePart::Old,
                        picture(RUNE),
                        atlas.picture(Sheet::Runes, rune_icon(old)),
                        Pickable::IGNORE,
                    ));
                    for x in [-1.0, 0.0, 1.0] {
                        for y in [-0.5, 0.8] {
                            stage.spawn((
                                ReforgePart::Shard(Vec2::new(x, y)),
                                round(0.0),
                                BackgroundColor(MUTED),
                                Pickable::IGNORE,
                            ));
                        }
                    }
                    stage.spawn((
                        ReforgePart::New,
                        picture(RUNE),
                        atlas.picture(Sheet::Runes, rune_icon(new)),
                        Visibility::Hidden,
                        Pickable::IGNORE,
                    ));
                });
        });
}

/// Where the top left corner of a square goes, from the middle of the stage.
fn place(offset: Vec2, size: f32) -> Node {
    Node {
        left: px((STAGE - size) / 2.0 + offset.x),
        top: px((STAGE - size) / 2.0 + offset.y),
        ..default()
    }
}

fn resize(node: &mut Node, offset: Vec2, size: f32) {
    let corner = place(offset, size);
    node.left = corner.left;
    node.top = corner.top;
    node.width = px(size);
    node.height = px(size);
}

pub(super) fn advance(
    mut commands: Commands,
    time: Res<Time>,
    mut scenes: Query<(Entity, &mut Reforge)>,
    mut parts: Query<(
        &ReforgePart,
        &mut Node,
        &mut Visibility,
        Option<&mut BackgroundColor>,
    )>,
) {
    let Some(age) = scenes.iter_mut().fold(None, |_, (entity, mut scene)| {
        scene.0 += time.delta_secs();
        if scene.0 >= LENGTH {
            commands.entity(entity).despawn();
        }
        Some(scene.0)
    }) else {
        return;
    };
    let crumbled = (age / CRUMBLE).min(1.0);
    let slid = ((age - CRUMBLE) / CRUMBLE).clamp(0.0, 1.0);
    // It rises when the new rune is in place, then fades.
    let flash = ((age - 2.0 * CRUMBLE) / (LENGTH - 2.0 * CRUMBLE)).clamp(0.0, 1.0);
    for (part, mut node, mut visibility, color) in &mut parts {
        match *part {
            ReforgePart::Old => resize(&mut node, Vec2::ZERO, RUNE * (1.0 - crumbled)),
            ReforgePart::New => {
                if age >= CRUMBLE {
                    *visibility = Visibility::Inherited;
                }
                let away = SLIDE * (1.0 - slid);
                resize(&mut node, Vec2::new(away, 0.0), RUNE * (1.0 - 0.4 * slid));
            }
            ReforgePart::Shard(to) => {
                let fall = Vec2::new(0.0, 50.0 * crumbled * crumbled);
                let size = 9.0 * (1.0 - crumbled);
                resize(&mut node, to * 44.0 * crumbled + fall, size);
            }
            ReforgePart::Flash => {
                if let Some(mut color) = color
                    && flash > 0.0
                {
                    color.0.set_alpha(0.6 * (1.0 - flash));
                }
            }
        }
    }
}
