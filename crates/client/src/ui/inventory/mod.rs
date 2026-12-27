//! Inventory, chest, vault, sacks and item details, with drag and drop.
//!
//! The windows are built again whenever their content changes. It happens a few
//! times per minute, and it keeps every slot equal to what the rules say.

mod container;
mod discard;
mod hands;
mod sack;
mod view;

use bevy::prelude::*;

use super::{chat::is_not_writing, window_place};
use crate::{
    actors::{Player, player::PlayerCommand},
    dungeons::Slot,
    gold::Gold,
    items::{
        chest::{AtChest, Chest, Chests},
        crafting::AtCrafter,
        inventory::{Inventory, Place},
        sack::AtSack,
        vault::AtVault,
    },
    keys::Action,
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    settings::Settings,
    state::AppState,
};
use container::SlotList;
pub use discard::Discarding;
use hands::follow_mouse;
pub use sack::{SackSlot, title as sack_title};
use view::View;
pub use view::{BAG_COLUMNS, SLOT_SIZE, draw_item, grid};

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
        app.init_resource::<InventoryWindow>()
            .init_resource::<Discarding>()
            .add_systems(
                Update,
                (
                    use_keys.run_if(is_not_writing),
                    make_room,
                    rebuild,
                    sack::count_down,
                    container::describe,
                    discard::ask,
                    follow_mouse,
                )
                    .chain()
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), (forget, discard::forget));
    }
}

fn forget(mut window: ResMut<InventoryWindow>) {
    *window = InventoryWindow::default();
}

/// The keys of the crafter are here too: only one of the two windows is open.
pub(super) fn use_keys(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    mut window: ResMut<InventoryWindow>,
    mut discarding: ResMut<Discarding>,
    player: Single<(Has<AtChest>, Has<AtVault>, Has<AtSack>, Has<AtSack>, Has<AtCrafter>), With<LocalPlayer>>,
    mut orders: MessageWriter<PlayerCommand>,
) {
    let is_leaving = keys.just_pressed(KeyCode::Escape);
    let is_asking_bag = keys.just_pressed(settings.keys.of(Action::Bag));
    if !is_leaving && !is_asking_bag {
        return;
    }
    let (is_at_chest, is_at_vault, is_at_sack, is_at_crafter) = *player;
    if is_leaving && discarding.0.is_some() {
        discarding.0 = None;
    } else if window.is_open || is_at_chest || is_at_vault || is_at_sack {
        close(&mut window, &mut orders);
    } else {
        if is_asking_bag {
            window.is_open = true;
        }
        if is_at_crafter {
            orders.write(PlayerCommand::CloseCrafter);
        }
    }
}

/// The window of a crafter takes the place of this one.
fn make_room(
    player: Single<Option<&AtCrafter>, With<LocalPlayer>>,
    mut last: Local<Option<AtCrafter>>,
    mut window: ResMut<InventoryWindow>,
) {
    let crafter = player.copied();
    if crafter.is_some() && *last != crafter && window.is_open {
        window.is_open = false;
        window.selected = None;
    }
    *last = crafter;
}

fn close(window: &mut InventoryWindow, orders: &mut MessageWriter<PlayerCommand>) {
    window.is_open = false;
    window.selected = None;
    orders.write(PlayerCommand::CloseChest);
    orders.write(PlayerCommand::CloseVault);
    orders.write(PlayerCommand::CloseSack);
}

type Owner = (
    &'static Player,
    Ref<'static, Inventory>,
    Ref<'static, Gold>,
    Option<&'static AtChest>,
    Has<AtVault>,
    Option<Ref<'static, AtSack>>,
);

/// What the player is looking into: the chest, the vault or a sack.
type Visit = (bool, bool, Option<Entity>);

fn rebuild(
    mut commands: Commands,
    atlas: Res<Atlas>,
    window: Res<InventoryWindow>,
    chests: Chests,
    buttons: Res<ButtonInput<MouseButton>>,
    player: Single<Owner, With<LocalPlayer>>,
    screen: Single<&Window, With<bevy::window::PrimaryWindow>>,
    scale: Res<UiScale>,
    mut last_wide: Local<bool>,
    (mut last_visit, mut is_stale): (Local<Visit>, Local<bool>),
    mut last_chest: Local<Chest>,
    lists: Query<&ScrollPosition, With<SlotList>>,
    drawn: Query<Entity, With<Windows>>,
) {
    let (player, inventory, gold, at_chest, is_at_vault, sack) = player.into_inner();
    let is_at_chest = at_chest.is_some();
    let chest = chests.open(at_chest);
    let visit = (
        is_at_chest,
        is_at_vault,
        sack.as_ref().map(|open| open.sack),
    );
    let is_another = window.is_changed() || *last_visit != visit;
    // Keep the compact width beside containers, where tips use the space
    // of the other window. Never rebuild a drag target during a resize.
    let wide = screen.width() / scale.0 >= 1600.0 && !is_at_vault && sack.is_none();
    *is_stale |= wide != *last_wide;
    *last_wide = wide;
    *is_stale |= inventory.is_changed() || gold.is_changed();
    *is_stale |= sack.as_ref().is_some_and(|open| open.is_changed());
    if *last_chest != *chest {
        *last_chest = chest.clone();
        *is_stale = true;
    }
    // Who gathers gets a piece at any moment: what the mouse is dragging must
    // still be there when it is let go.
    let is_busy = buttons.pressed(MouseButton::Left);
    if !is_another && (!*is_stale || is_busy) {
        return;
    }
    *is_stale = false;
    *last_visit = visit;
    // The new list starts from where the player had moved the old one.
    let list_at = lists.iter().next().cloned().unwrap_or_default();
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if !window.is_open && !is_at_chest && !is_at_vault && sack.is_none() {
        return;
    }
    let view = View {
        atlas: &atlas,
        inventory: &inventory,
        gold: *gold,
        chest,
        owner: if at_chest.is_some_and(|at| Slot::at(at.0).is_some()) {
            "Cassa del dungeon"
        } else {
            "Cassa del drago"
        },
        selected: window.selected,
        is_at_vault,
        is_at_sack: sack.is_some(),
    };
    commands
        .spawn((
            Windows,
            window_place(),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|windows| {
            if is_at_chest {
                view.chest(windows);
            }
            if is_at_vault {
                view.vault(windows, list_at.clone());
            }
            if let Some(sack) = &sack {
                view.sack(windows, sack, list_at);
            }
            view.details(windows, is_at_chest);
            view.inventory(windows, wide, &player.name);
        });
}
