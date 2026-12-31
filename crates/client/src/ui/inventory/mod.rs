//! Inventory, chest, vault, sacks and item details, with drag and drop.
//!
//! The windows are built again whenever their content changes. It happens a few
//! times per minute, and it keeps every slot equal to what the rules say.

mod container;
mod discard;
mod hands;
mod sack;
mod split;
mod tab_dialog;
mod vault;
mod view;
pub(super) use view::{InventoryPanel, StatsTab};

use bevy::prelude::*;

use super::{
    chat::{self, is_not_writing},
    friends,
    guild::GuildWindow,
    left_sidebar,
    weight::Load,
    window_place,
};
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
pub use split::{Split, Splitting};
pub use tab_dialog::{TabDialog, Target};
pub use vault::{Filter, TabRow, VaultWindow};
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
            .init_resource::<Splitting>()
            .add_plugins(vault::VaultPlugin)
            .add_systems(
                Update,
                (
                    vault::follow_server,
                    use_keys.run_if(is_not_writing),
                    make_room,
                    one_left_sidebar,
                    rebuild,
                    vault::draw_list,
                    vault::turn_arrow,
                    vault::show_search,
                    sack::count_down,
                    container::describe,
                    discard::ask,
                    split::draw,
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
                (tab_dialog::write, vault::write_search, split::write)
                    .after(DrawSet::Input)
                    .after(use_keys)
                    // The key that leaves a field must not open the chat.
                    .after(chat::write)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), (forget, discard::forget));
    }
}

fn forget(mut window: ResMut<InventoryWindow>, mut splitting: ResMut<Splitting>) {
    splitting.0 = None;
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

/// The vault takes the left of the screen, like the guild and the friends: what
/// was opened last stays.
fn one_left_sidebar(
    player: Single<Has<AtVault>, With<LocalPlayer>>,
    mut guild: ResMut<GuildWindow>,
    mut friends: ResMut<friends::Open>,
    (mut was_at_vault, mut was_open): (Local<bool>, Local<bool>),
    mut orders: MessageWriter<PlayerCommand>,
) {
    let is_at_vault = *player;
    let mut is_open = guild.is_open || friends.0;
    if is_at_vault && !*was_at_vault {
        if guild.is_open {
            guild.is_open = false;
            guild.field = None;
        }
        if friends.0 {
            friends.close();
        }
        is_open = false;
    } else if is_at_vault && is_open && !*was_open {
        orders.write(PlayerCommand::CloseVault);
    }
    *was_at_vault = is_at_vault;
    *was_open = is_open;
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

/// What the player is looking into: the chest, the vault with its tab and what is
/// looked for in it, or a sack.
type Visit = (bool, bool, Option<Entity>, WhichTab, Filter);

/// Below this width the full card of an item does not fit between the two
/// sidebars.
const FULL_CARD_WIDTH: f32 = 1366.0;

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
    mut last_narrow: Local<bool>,
    (guild_window, friends): (Res<GuildWindow>, Res<friends::Open>),
    (mut last_visit, mut is_stale): (Local<Visit>, Local<bool>),
    mut last_shown: Local<Shown>,
    (vault, settings): (Res<VaultWindow>, Res<Settings>),
    lists: Query<(&SlotList, &ScrollPosition)>,
    drawn: Query<Entity, With<Windows>>,
) {
    let (player, inventory, gold, at_chest, is_at_vault, sack, tabs, open, guild, riding, team) =
        player.into_inner();
    let is_at_chest = at_chest.is_some();
    let chest = chests.open(at_chest);
    let tab = vault.shown(open);
    // The guild or the friends may be there before the server closes the vault.
    let shows_vault = is_at_vault && !guild_window.is_open && !friends.0;
    let visit = (
        is_at_chest,
        shows_vault,
        sack.as_ref().map(|open| open.sack),
        tab,
        vault.filter,
    );
    let is_another = window.is_changed() || *last_visit != visit;
    let loot = is_at_chest || sack.is_some();
    // Never rebuild a drag target during a resize.
    let is_narrow = shows_vault && screen.width() / scale.0 < FULL_CARD_WIDTH;
    *is_stale |= is_narrow != *last_narrow;
    *last_narrow = is_narrow;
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
    // The new lists start from where the player had moved the old ones.
    let list_at = |wanted: SlotList| {
        let list = lists.iter().find(|(list, _)| **list == wanted);
        list.map(|(_, at)| at.clone()).unwrap_or_default()
    };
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
        filter: vault.filter,
        is_narrow,
    };
    if loot {
        commands
            .spawn((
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
            ))
            .with_children(|center| {
                if is_at_chest {
                    view.chest(center);
                } else if let Some(sack) = &sack {
                    view.sack(center, sack, list_at(SlotList::Sack));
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
            view.inventory(windows, list_at(SlotList::Bag), &player.name);
        });
    if shows_vault {
        commands
            .spawn((
                Windows,
                left_sidebar(),
                Pickable::IGNORE,
                GlobalZIndex(2),
                DespawnOnExit(AppState::Playing),
            ))
            .with_children(|side| view.vault(side, list_at(SlotList::Vault)));
    }
    if window.selected.is_some() {
        commands
            .spawn((
                Windows,
                Node {
                    position_type: PositionType::Absolute,
                    width: percent(100),
                    height: percent(100),
                    ..default()
                },
                Pickable::IGNORE,
                DespawnOnExit(AppState::Playing),
            ))
            .with_children(|screen| view.details(screen, is_at_chest, loot, window.detail_offset));
    }
}
