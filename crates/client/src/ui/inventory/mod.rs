//! Inventory, chest and item details, with drag and drop.
//!
//! The windows are built again whenever their content changes. It happens a few
//! times per minute, and it keeps every slot equal to what the rules say.

mod hands;
mod view;

use bevy::prelude::*;

use super::{chat::is_not_writing, minimap};
use crate::{
    actors::{Speed, player::PlayerCommand},
    combat::damage::{Health, Power},
    items::{
        chest::{AtChest, Chest},
        inventory::{Inventory, Place},
    },
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    state::AppState,
};
use hands::follow_mouse;
use view::View;

#[derive(Resource, Default, Debug)]
pub struct InventoryWindow {
    pub is_open: bool,
    /// Item described next to the inventory.
    pub selected: Option<Place>,
}

/// Root of all the windows.
#[derive(Component)]
struct Windows;

/// Square that holds an item, where items can be dropped.
#[derive(Component, Clone, Copy)]
pub struct ItemSlot(pub Place);

/// Copy of the icon that follows the mouse.
#[derive(Component)]
struct Ghost;

pub struct InventoryPlugin;

impl Plugin for InventoryPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InventoryWindow>().add_systems(
            Update,
            (use_keys.run_if(is_not_writing), rebuild, follow_mouse)
                .chain()
                .after(DrawSet::Input)
                .run_if(in_state(AppState::Playing)),
        );
    }
}

pub(super) fn use_keys(
    keys: Res<ButtonInput<KeyCode>>,
    mut window: ResMut<InventoryWindow>,
    at_chest: Query<(), (With<LocalPlayer>, With<AtChest>)>,
    mut orders: MessageWriter<PlayerCommand>,
) {
    let is_open = window.is_open || !at_chest.is_empty();
    let closes = keys.just_pressed(KeyCode::Escape) || keys.just_pressed(KeyCode::KeyI);
    if is_open && closes {
        close(&mut window, &mut orders);
    } else if keys.just_pressed(KeyCode::KeyI) {
        window.is_open = true;
    }
}

fn close(window: &mut InventoryWindow, orders: &mut MessageWriter<PlayerCommand>) {
    window.is_open = false;
    window.selected = None;
    orders.write(PlayerCommand::CloseChest);
}

type Wearer<'w, 's> = Single<
    'w,
    's,
    (
        Ref<'static, Inventory>,
        &'static Health,
        Ref<'static, Power>,
        Ref<'static, Speed>,
        Has<AtChest>,
    ),
    With<LocalPlayer>,
>;

fn rebuild(
    mut commands: Commands,
    atlas: Res<Atlas>,
    window: Res<InventoryWindow>,
    chest: Res<Chest>,
    player: Wearer,
    mut was_at_chest: Local<bool>,
    drawn: Query<Entity, With<Windows>>,
) {
    let (inventory, health, power, speed, is_at_chest) = player.into_inner();
    let is_stale = window.is_changed()
        || inventory.is_changed()
        || chest.is_changed()
        || power.is_changed()
        || speed.is_changed()
        || *was_at_chest != is_at_chest;
    if !is_stale {
        return;
    }
    *was_at_chest = is_at_chest;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if !window.is_open && !is_at_chest {
        return;
    }
    let view = View {
        atlas: &atlas,
        inventory: &inventory,
        chest: &chest,
        selected: window.selected,
    };
    commands
        .spawn((
            Windows,
            Node {
                position_type: PositionType::Absolute,
                // Beside the map of the corner, which stays readable.
                right: px(minimap::WIDTH + 30.0),
                top: px(0),
                bottom: px(70),
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|windows| {
            if is_at_chest {
                view.chest(windows);
            }
            view.details(windows);
            view.inventory(windows, (health, &power, &speed));
        });
}
