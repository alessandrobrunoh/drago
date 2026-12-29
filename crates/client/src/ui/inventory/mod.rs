//! Inventory, chest, vault, sacks and item details, with drag and drop.
//!
//! The windows are built again whenever their content changes. It happens a few
//! times per minute, and it keeps every slot equal to what the rules say.

mod container;
mod discard;
mod hands;
mod sack;
mod tab_dialog;
mod vault;
mod view;
pub(super) use view::{InventoryPanel, StatsTab};

use bevy::prelude::*;

use super::{chat::is_not_writing, weight::Load, window_place};
use crate::{
    actors::{Player, player::PlayerCommand},
    battle::Team,
    dungeons::Slot,
    gold::Gold,
    guilds::GuildTag,
    items::{
        chest::{AtChest, Chest, Chests},
        crafting::AtCrafter,
        inventory::{Inventory, Place},
        sack::AtSack,
        tabs::{OpenTab, TabList, WhichTab},
        vault::AtVault,
    },
    keys::Action,
    mounts::Riding,
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    settings::{Settings, Theme},
    state::AppState,
};
use container::SlotList;
pub use discard::Discarding;
use hands::follow_mouse;
pub use sack::{SackSlot, title as sack_title};
pub use tab_dialog::{TabDialog, Target};
pub use vault::{TabRow, VaultWindow};
use view::View;
pub use view::{BAG_COLUMNS, SLOT_SIZE, draw_item, grid};

#[derive(Resource, Default, Debug)]
pub struct InventoryWindow {
    pub is_open: bool,
    /// Item described next to the inventory.
    pub selected: Option<Place>,
    pub(super) detail_offset: Vec2,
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
            .add_plugins(vault::VaultPlugin)
            .add_systems(
                Update,
                (
                    vault::follow_server,
                    use_keys.run_if(is_not_writing),
                    make_room,
                    rebuild,
                    vault::draw_list,
                    vault::turn_arrow,
                    sack::count_down,
                    container::describe,
                    discard::ask,
                    tab_dialog::follow,
                    tab_dialog::draw,
                    vault::watch_pointer,
                    follow_mouse,
                )
                    .chain()
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                Update,
                tab_dialog::write
                    .after(DrawSet::Input)
                    .after(use_keys)
                    // The key that leaves the field must not open the chat.
                    .after(super::chat::write)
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
    player: Single<(Has<AtChest>, Has<AtVault>, Has<AtSack>, Has<AtCrafter>), With<LocalPlayer>>,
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
    Option<&'static TabList>,
    Option<&'static OpenTab>,
    Option<&'static GuildTag>,
    Option<&'static Riding>,
    Has<Team>,
);

/// What the player is looking into: the chest, the vault and its tab, or a sack.
type Visit = (bool, bool, Option<Entity>, WhichTab);

/// What else the windows show, to draw them again when it changes.
#[derive(Default, PartialEq)]
struct Shown {
    chest: Chest,
    tabs: Option<TabList>,
    open: Option<OpenTab>,
    guild: Option<GuildTag>,
    load: Option<Load>,
    theme: Theme,
}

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
    mut last_shown: Local<Shown>,
    (vault, settings): (Res<VaultWindow>, Res<Settings>),
    lists: Query<&ScrollPosition, With<SlotList>>,
    drawn: Query<Entity, With<Windows>>,
) {
    let (player, inventory, gold, at_chest, is_at_vault, sack, tabs, open, guild, riding, team) =
        player.into_inner();
    let is_at_chest = at_chest.is_some();
    let chest = chests.open(at_chest);
    let tab = vault.shown(open);
    let visit = (
        is_at_chest,
        is_at_vault,
        sack.as_ref().map(|open| open.sack),
        tab,
    );
    let is_another = window.is_changed() || *last_visit != visit;
    // Keep the compact width beside containers, where tips use the space
    // of the other window. Never rebuild a drag target during a resize.
    let loot = is_at_chest || sack.is_some();
    let wide = screen.width() / scale.0 >= 1600.0 && !is_at_vault && !loot;
    *is_stale |= wide != *last_wide;
    *last_wide = wide;
    *is_stale |= inventory.is_changed() || gold.is_changed();
    *is_stale |= sack.as_ref().is_some_and(|open| open.is_changed());
    // Nothing is carried on the island of the battles.
    let load = (!team).then(|| Load::of(&inventory, riding));
    let now = Shown {
        chest: chest.clone(),
        tabs: tabs.cloned(),
        open: open.cloned(),
        guild: guild.cloned(),
        load,
        theme: settings.theme,
    };
    if *last_shown != now {
        *last_shown = now;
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
        tabs,
        open,
        shown: tab,
        guild,
        load,
        theme: settings.theme,
    };
    if loot {
        commands.spawn((
            Windows,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        )).with_children(|center| {
            if is_at_chest {
                view.chest(center);
            } else if let Some(sack) = &sack {
                view.sack(center, sack, list_at.clone());
            }
        });
    }
    commands
        .spawn((
            Windows,
            Node {
                right: px(super::SIDEBAR_EDGE),
                top: px(super::SIDEBAR_TOP),
                bottom: px(super::SIDEBAR_EDGE),
                align_items: AlignItems::FlexStart,
                ..window_place()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|windows| {
            if is_at_vault {
                view.vault(windows, list_at.clone());
            }
            view.inventory(windows, wide, loot, &player.name);
        });
    if window.selected.is_some() {
        commands.spawn((
            Windows,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        )).with_children(|screen| view.details(screen, is_at_chest, loot, window.detail_offset));
    }
}
