//! The window of the vault: one selector for all the tabs, the slots of the one
//! that is chosen and its weight.

use bevy::{input::InputSystems, picking::hover::HoverMap, prelude::*};

use super::{
    Ghost, ItemSlot,
    container::{ROWS, SlotList},
    hands::{Hands, deposit_materials},
    tab_dialog::TabDialog,
    view::{BAG_COLUMNS, GAP, SLOT_SIZE, View, grid},
};
use crate::{
    actors::player::PlayerCommand,
    config::{TAB_WEIGHT, VAULT_SLOTS},
    guilds::{GuildTag, OwnGuild, Permission},
    items::{
        catalog::ItemId,
        inventory::Place,
        tabs::{OpenTab, TabInfo, TabList, WhichTab},
        vault::AtVault,
    },
    online::LocalPlayer,
    render::atlas::Atlas,
    settings::{Settings, Theme},
    state::AppState,
    ui::{
        EDGE, GOLD, MUTED, RED, SLOT, TAB_COLORS, TEXT, button, chat::Chat, framed, gold_text,
        label, look_picker, scroll, style::Surface, style::paper_text, text_button, weight,
    },
};

/// What the player is doing with the tabs. It is forgotten on walking away.
#[derive(Resource, Default, Debug)]
pub struct VaultWindow {
    pub is_list_open: bool,
    /// The dialog that buys a tab, or changes how one looks.
    pub dialog: Option<TabDialog>,
    /// The tab just chosen, until the server shows it.
    asked: Option<WhichTab>,
    /// The list was opened by dragging something over the selector.
    is_dragged_open: bool,
}

impl VaultWindow {
    /// Whether the keyboard is for the name of a tab only.
    pub fn is_writing(&self) -> bool {
        self.dialog.as_ref().is_some_and(|dialog| dialog.is_writing)
    }

    /// The tab on the screen, whether its content is here or not.
    pub fn shown(&self, open: Option<&OpenTab>) -> WhichTab {
        self.asked
            .unwrap_or_else(|| open.map_or(WhichTab::Main, |open| open.id))
    }

    /// A tab was asked for: until it is here its slots wait.
    pub(super) fn ask_for(&mut self, tab: WhichTab) {
        self.asked = Some(tab);
    }

    fn close_list(&mut self) {
        self.is_list_open = false;
        self.is_dragged_open = false;
    }
}

/// The content of the tab on the screen.
#[derive(Clone, Copy)]
pub(super) enum Content<'a> {
    /// Principale, which is a part of the inventory.
    Main,
    Open(&'a OpenTab),
    /// Asked, and not here yet. The items of the tab before are not shown.
    Waiting,
}

impl<'a> Content<'a> {
    pub(super) fn of(shown: WhichTab, open: Option<&'a OpenTab>) -> Self {
        match open {
            _ if shown == WhichTab::Main => Self::Main,
            Some(open) if open.id == shown => Self::Open(open),
            _ => Self::Waiting,
        }
    }
}

/// The selector and what hangs from it: a click elsewhere closes the list.
#[derive(Component)]
pub(super) struct Selector;

/// The list of the tabs, under the selector.
#[derive(Component)]
pub(super) struct TabMenu;

/// A row of the list, where a dragged item can be dropped.
#[derive(Component, Clone, Copy, Debug)]
pub struct TabRow(pub WhichTab);

pub(super) struct VaultPlugin;

impl Plugin for VaultPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<VaultWindow>()
            .add_systems(
                PreUpdate,
                // The same press must not close the window under it.
                use_escape
                    .after(InputSystems)
                    .run_if(in_state(AppState::Playing))
                    .run_if(|chat: Res<Chat>| !chat.is_open()),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut window: ResMut<VaultWindow>) {
    *window = VaultWindow::default();
}

fn use_escape(mut keys: ResMut<ButtonInput<KeyCode>>, mut window: ResMut<VaultWindow>) {
    let is_open = window.dialog.is_some() || window.is_list_open;
    if !is_open || !keys.clear_just_pressed(KeyCode::Escape) {
        return;
    }
    if window.dialog.take().is_none() {
        window.close_list();
    }
}

/// Forgets what the server has answered, or what is not there any more.
pub(super) fn follow_server(
    player: Single<(Has<AtVault>, Option<&OpenTab>, Option<&TabList>), With<LocalPlayer>>,
    mut window: ResMut<VaultWindow>,
) {
    let (is_at_vault, open, list) = *player;
    if !is_at_vault {
        if window.is_list_open || window.dialog.is_some() || window.asked.is_some() {
            *window = VaultWindow::default();
        }
        return;
    }
    let Some(asked) = window.asked else {
        return;
    };
    let is_answered = asked == open.map_or(WhichTab::Main, |open| open.id);
    let is_gone = list.is_some_and(|list| !list.own.is_empty() && find(list, asked).is_none());
    if is_answered || is_gone {
        window.asked = None;
    }
}

pub(super) fn find(list: &TabList, tab: WhichTab) -> Option<&TabInfo> {
    list.own
        .iter()
        .chain(&list.guild)
        .find(|info| info.id == tab)
}

/// What the row says when not everything is allowed.
fn limit_text(info: &TabInfo) -> Option<&'static str> {
    match (info.can_put, info.can_take) {
        (true, true) => None,
        (true, false) => Some("solo mettere"),
        (false, true) => Some("solo prendere"),
        (false, false) => Some("solo guardare"),
    }
}

fn is_full(info: &TabInfo) -> bool {
    usize::from(info.used) >= VAULT_SLOTS || info.weight >= TAB_WEIGHT
}

/// Principale before the server has told anything about it.
fn main_info(used: usize) -> TabInfo {
    TabInfo {
        id: WhichTab::Main,
        look: crate::items::tabs::TabLook::main(),
        used: used as u8,
        weight: 0.0,
        can_put: true,
        can_take: true,
    }
}

impl View<'_> {
    pub(super) fn vault(&self, parent: &mut ChildSpawnerCommands, at: ScrollPosition) {
        let shown = self.shown;
        let info = self
            .tabs
            .and_then(|list| find(list, shown))
            .cloned()
            .unwrap_or_else(|| main_info(self.inventory.vault_used()));
        let content = Content::of(shown, self.open);
        parent
            .spawn(framed(Node::default(), Surface::Paper))
            .with_children(|panel| {
                // The inventory beside it closes both.
                panel.spawn((
                    Node {
                        padding: UiRect::axes(px(10), px(6)),
                        ..default()
                    },
                    Surface::Ribbon,
                    Pickable::IGNORE,
                    children![label(self.atlas, "Deposito", 30.0, GOLD)],
                ));
                self.selector(panel, &info);
                panel
                    .spawn((
                        SlotList,
                        Node {
                            max_height: px(ROWS * (SLOT_SIZE + GAP)),
                            overflow: Overflow::scroll_y(),
                            ..grid(BAG_COLUMNS)
                        },
                        at,
                    ))
                    .observe(scroll)
                    .with_children(|slots| {
                        for index in 0..VAULT_SLOTS {
                            match content {
                                Content::Main => self.slot(slots, Place::Vault(index)),
                                Content::Open(open) => {
                                    let rights = (open.can_put, open.can_take);
                                    self.tab_slot(slots, Place::Tab(index), rights);
                                }
                                Content::Waiting => waiting_slot(slots),
                            }
                        }
                    });
                self.vault_footer(panel, &info, content);
                let hint = "Clic destro: ritira    Rotella: scorri";
                panel.spawn(paper_text(self.atlas, hint, 18.0));
            });
    }

    fn selector(&self, parent: &mut ChildSpawnerCommands, info: &TabInfo) {
        parent
            .spawn((
                Selector,
                Node {
                    flex_direction: FlexDirection::Column,
                    flex_shrink: 0.0,
                    ..default()
                },
            ))
            .with_children(|holder| {
                let mut closed = holder.spawn((
                    Node {
                        // It does not grow with a long name.
                        width: percent(100),
                        height: px(46),
                        padding: px(10).horizontal(),
                        border: px(2).all(),
                        column_gap: px(8),
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BorderColor::all(EDGE),
                ));
                button(&mut closed, SLOT);
                closed.insert(Surface::Button);
                closed.observe(toggle_list).with_children(|row| {
                    look_picker::tile(row, self.atlas, info.look.icon, info.look.color, 32.0, 24.0);
                    name_text(row, self.atlas, &info.look.name, TEXT, 0.0);
                    let guild = self.guild.filter(|_| matches!(info.id, WhichTab::Guild(_)));
                    let mut room = row.spawn((
                        Node {
                            flex_grow: 1.0,
                            flex_basis: px(0),
                            min_width: px(0),
                            overflow: Overflow::clip(),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ));
                    if let Some(guild) = guild {
                        room.with_child((
                            label(self.atlas, &*guild.name, 18.0, color_of(guild.color)),
                            TextLayout::no_wrap(),
                        ));
                    }
                    if let Some(limit) = limit_text(info) {
                        row.spawn((
                            label(self.atlas, limit, 18.0, MUTED),
                            TextLayout::no_wrap(),
                        ));
                    }
                    count_text(row, self.atlas, info);
                    arrow(row);
                });
            });
    }

    fn vault_footer(&self, parent: &mut ChildSpawnerCommands, info: &TabInfo, content: Content) {
        parent
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    column_gap: px(10),
                    min_height: px(34),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                if matches!(content, Content::Waiting) {
                    row.spawn(paper_text(self.atlas, "Apro la scheda…", 18.0));
                    return;
                }
                row.spawn((
                    paper_text(self.atlas, weight::of_text(info.weight, TAB_WEIGHT), 18.0),
                    TextLayout::no_wrap(),
                ));
                weight::meter(row, info.weight / TAB_WEIGHT, info.weight >= TAB_WEIGHT);
                if info.can_put {
                    text_button(row, self.atlas, "Deposita materiali", SLOT)
                        .observe(deposit_materials);
                } else {
                    off_button(row, self.atlas, "Deposita materiali");
                }
            });
    }
}

/// A button that does nothing now.
pub(super) fn off_button(parent: &mut ChildSpawnerCommands, atlas: &Atlas, text: &str) {
    parent.spawn((
        crate::ui::button_frame(Color::srgb_u8(92, 86, 92)),
        children![label(atlas, text, 20.0, MUTED)],
    ));
}

fn color_of(color: u8) -> Color {
    TAB_COLORS.get(usize::from(color)).copied().unwrap_or(TEXT)
}

fn name_text(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    name: &str,
    color: Color,
    grow: f32,
) {
    parent.spawn((
        Node {
            flex_grow: grow,
            flex_shrink: 0.0,
            ..default()
        },
        label(atlas, name, 22.0, color),
        TextLayout::no_wrap(),
    ));
}

/// "17/48", red when the tab takes nothing more.
fn count_text(parent: &mut ChildSpawnerCommands, atlas: &Atlas, info: &TabInfo) {
    let color = if is_full(info) {
        RED.lighter(0.12)
    } else {
        TEXT
    };
    parent.spawn((
        label(atlas, format!("{}/{VAULT_SLOTS}", info.used), 20.0, color),
        TextLayout::no_wrap(),
    ));
}

/// A small triangle of pixels, pointing up while the list is open.
#[derive(Component)]
pub(super) struct Arrow;

/// Without drawing the window again, which may be under a drag.
pub(super) fn turn_arrow(
    window: Res<VaultWindow>,
    arrows: Query<&Children, With<Arrow>>,
    mut rows: Query<&mut Node>,
) {
    for children in &arrows {
        for (place, &child) in children.into_iter().enumerate() {
            let step = if window.is_list_open {
                place + 1
            } else {
                4 - place
            };
            if let Ok(mut node) = rows.get_mut(child)
                && node.width != px(step as f32 * 4.0)
            {
                node.width = px(step as f32 * 4.0);
            }
        }
    }
}

fn arrow(parent: &mut ChildSpawnerCommands) {
    parent
        .spawn((
            Arrow,
            Node {
                width: px(16),
                flex_shrink: 0.0,
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|rows| {
            for width in [16, 12, 8, 4] {
                rows.spawn((
                    Node {
                        width: px(width),
                        height: px(3),
                        ..default()
                    },
                    BackgroundColor(TEXT),
                    Pickable::IGNORE,
                ));
            }
        });
}

/// A square whose content is on its way.
fn waiting_slot(parent: &mut ChildSpawnerCommands) {
    parent.spawn((
        Surface::Trim,
        Node {
            width: px(SLOT_SIZE),
            height: px(SLOT_SIZE),
            border: px(3).all(),
            ..default()
        },
        BackgroundColor(SLOT.with_alpha(0.35)),
        BorderColor::all(EDGE.with_alpha(0.35)),
        Pickable::IGNORE,
    ));
}

fn toggle_list(click: On<PointerClick>, mut window: ResMut<VaultWindow>) {
    if click.button != PointerButton::Primary {
        return;
    }
    if window.is_list_open {
        window.close_list();
    } else {
        window.is_list_open = true;
        window.is_dragged_open = false;
    }
}

/// Opens the list under what is dragged, and closes it on a click elsewhere.
pub(super) fn watch_pointer(
    buttons: Res<ButtonInput<MouseButton>>,
    hovered: Res<HoverMap>,
    parents: Query<&ChildOf>,
    selectors: Query<(), With<Selector>>,
    ghosts: Query<(), With<Ghost>>,
    mut window: ResMut<VaultWindow>,
) {
    let is_over = || {
        hovered
            .values()
            .flat_map(|entities| entities.keys())
            .any(|entity| {
                selectors.contains(*entity)
                    || parents
                        .iter_ancestors(*entity)
                        .any(|ancestor| selectors.contains(ancestor))
            })
    };
    let is_dragging = buttons.pressed(MouseButton::Left) && !ghosts.is_empty();
    if !window.is_list_open {
        if is_dragging && is_over() {
            window.is_list_open = true;
            window.is_dragged_open = true;
        }
        return;
    }
    let is_click = buttons.any_just_pressed([MouseButton::Left, MouseButton::Right]);
    // What was only dragged across does not stay open.
    let is_passed =
        window.is_dragged_open && (is_dragging || buttons.just_released(MouseButton::Left));
    if (is_click || is_passed) && !is_over() {
        window.close_list();
    }
}

type Listed = (
    Option<&'static TabList>,
    Option<&'static OpenTab>,
    Option<&'static GuildTag>,
);

/// What the list shows, to draw it again only when it changes.
#[derive(Clone, PartialEq)]
pub(super) struct Menu {
    list: TabList,
    guild: Option<GuildTag>,
    shown: WhichTab,
    theme: Theme,
}

/// Apart from the window, which must stay as it is while an item is dragged.
pub(super) fn draw_list(
    mut commands: Commands,
    atlas: Res<Atlas>,
    settings: Res<Settings>,
    window: Res<VaultWindow>,
    player: Single<Listed, With<LocalPlayer>>,
    selector: Query<Entity, With<Selector>>,
    mut drawn: Local<Option<(Entity, Menu)>>,
    menus: Query<(Entity, &ScrollPosition), With<TabMenu>>,
) {
    let (list, open, guild) = *player;
    let wanted = selector
        .iter()
        .next()
        .filter(|_| window.is_list_open)
        .map(|holder| {
            let menu = Menu {
                list: list.cloned().unwrap_or_default(),
                guild: guild.cloned(),
                shown: window.shown(open),
                theme: settings.theme,
            };
            (holder, menu)
        });
    if *drawn == wanted && (wanted.is_none() || !menus.is_empty()) {
        return;
    }
    let mut at = ScrollPosition::default();
    for (entity, scrolled) in &menus {
        at = scrolled.clone();
        commands.entity(entity).try_despawn();
    }
    drawn.clone_from(&wanted);
    let Some((holder, menu)) = wanted else {
        return;
    };
    let dark = match menu.theme {
        Theme::Leather => Color::srgb_u8(55, 32, 38),
        Theme::Iron => Color::srgb_u8(31, 27, 46),
    };
    commands.entity(holder).with_children(|holder| {
        holder
            .spawn((
                TabMenu,
                Node {
                    position_type: PositionType::Absolute,
                    left: px(0),
                    right: px(0),
                    top: percent(100),
                    max_height: px(330),
                    padding: px(6).all(),
                    border: px(2).all(),
                    flex_direction: FlexDirection::Column,
                    row_gap: px(2),
                    overflow: Overflow::scroll_y(),
                    ..default()
                },
                BackgroundColor(dark),
                BorderColor::all(EDGE),
                // Over the slots, under what is dragged.
                GlobalZIndex(6),
                at,
            ))
            .observe(scroll)
            .with_children(|rows| {
                category(rows, &atlas, "PERSONALI".to_owned(), GOLD);
                for info in &menu.list.own {
                    row(rows, &atlas, info, menu.shown, dark);
                }
                if menu.list.own_price > 0 {
                    add_row(rows, &atlas, menu.list.own_price, false, dark);
                }
                if let Some(guild) = &menu.guild {
                    let name = guild.name.to_uppercase();
                    category(rows, &atlas, name, color_of(guild.color));
                    for info in &menu.list.guild {
                        row(rows, &atlas, info, menu.shown, dark);
                    }
                    if let Some(price) = menu.list.guild_price {
                        add_row(rows, &atlas, price, true, dark);
                    }
                }
            });
    });
}

fn category(parent: &mut ChildSpawnerCommands, atlas: &Atlas, name: String, color: Color) {
    parent.spawn((
        Node {
            flex_shrink: 0.0,
            padding: UiRect::new(px(6), px(6), px(5), px(1)),
            ..default()
        },
        label(atlas, name, 18.0, color),
        TextLayout::no_wrap(),
    ));
}

fn row_node(height: f32) -> Node {
    Node {
        height: px(height),
        flex_shrink: 0.0,
        padding: px(6).horizontal(),
        border: px(2).all(),
        column_gap: px(8),
        align_items: AlignItems::Center,
        ..default()
    }
}

fn row(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    info: &TabInfo,
    shown: WhichTab,
    dark: Color,
) {
    let is_shown = info.id == shown;
    let (color, edge) = if is_shown {
        (Color::srgb_u8(85, 53, 58), EDGE)
    } else {
        (dark, Color::NONE)
    };
    let mut entity = parent.spawn((TabRow(info.id), row_node(44.0), BorderColor::all(edge)));
    button(&mut entity, color);
    let icon: ItemId = info.look.icon;
    let full = is_full(info);
    entity
        .observe(choose)
        .observe(drop_on_tab)
        .with_children(|row| {
            look_picker::tile(row, atlas, icon, info.look.color, 34.0, 26.0);
            let name = if full { RED.lighter(0.12) } else { TEXT };
            name_text(row, atlas, &info.look.name, name, 1.0);
            if let Some(limit) = limit_text(info) {
                row.spawn((label(atlas, limit, 18.0, MUTED), TextLayout::no_wrap()));
            }
            count_text(row, atlas, info);
        });
}

fn add_row(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    price: u64,
    is_guild: bool,
    dark: Color,
) {
    let mut entity = parent.spawn((row_node(36.0), BorderColor::all(Color::NONE)));
    button(&mut entity, dark);
    let text = format!("+ Aggiungi tab ({})", gold_text(price));
    entity
        .observe(
            move |click: On<PointerClick>, mut window: ResMut<VaultWindow>| {
                if click.button == PointerButton::Primary {
                    window.close_list();
                    window.dialog = Some(TabDialog::buy(is_guild, price));
                }
            },
        )
        .with_child(label(atlas, text, 21.0, GOLD));
}

/// Left click shows a tab, right click changes how it looks.
fn choose(
    click: On<PointerClick>,
    rows: Query<&TabRow>,
    player: Single<(Option<&OpenTab>, Option<&TabList>), With<LocalPlayer>>,
    guild: Res<OwnGuild>,
    mut window: ResMut<VaultWindow>,
    mut orders: MessageWriter<PlayerCommand>,
) {
    let Ok(&TabRow(tab)) = rows.get(click.event_target()) else {
        return;
    };
    let (open, list) = *player;
    match click.button {
        PointerButton::Primary => {
            window.close_list();
            if window.shown(open) != tab {
                window.asked = Some(tab);
                orders.write(PlayerCommand::OpenTab(tab));
            }
        }
        PointerButton::Secondary => {
            let may_edit = !matches!(tab, WhichTab::Guild(_))
                || guild
                    .view
                    .as_ref()
                    .is_some_and(|view| view.has(Permission::ManageTabs));
            if may_edit && let Some(info) = list.and_then(|list| find(list, tab)) {
                window.close_list();
                window.dialog = Some(TabDialog::edit(tab, &info.look));
            }
        }
        PointerButton::Middle => {}
    }
}

/// An item dropped on a row moves into that tab.
fn drop_on_tab(
    drop: On<PointerDragDrop>,
    rows: Query<&TabRow>,
    slots: Query<&ItemSlot>,
    mut hands: Hands,
) {
    if drop.button != PointerButton::Primary {
        return;
    }
    let Ok(&TabRow(tab)) = rows.get(drop.event_target()) else {
        return;
    };
    let Ok(&ItemSlot(from)) = slots.get(drop.dropped) else {
        return;
    };
    hands.vault.close_list();
    hands.move_to_tab(from, tab);
}
