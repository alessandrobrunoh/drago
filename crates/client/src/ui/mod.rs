//! Interface: starting screen, combat information and inventory. Sizes are
//! designed at 1920x1080 and kept usable down to 1280x720.

use bevy::{input::mouse::MouseScrollUnit, prelude::*};

pub mod badges;
pub mod battle;
pub mod chat;
mod companions;
pub mod condition_line;
pub mod crafting;
pub mod death;
pub mod dungeon;
pub mod durability_bar;
pub(crate) mod friends;
mod gains;
pub mod guild;
pub mod hud;
pub mod inspect;
pub mod inventory;
pub mod item_card;
pub mod lobby;
pub mod login;
pub mod look_picker;
mod mail;
pub mod market;
pub mod menu;
pub mod minimap;
pub mod party;
pub mod rarity_color;
pub mod rarity_frame;
pub mod runic;
pub mod scoreboard;
pub mod services;
pub mod settings;
pub mod siege;
pub(crate) mod skin;
mod speed;
pub mod stats;
pub mod statuses;
mod style;
pub mod waypoint;
mod weight;
pub mod world_map;

use crate::{
    items::inventory::Item,
    render::{
        atlas::Atlas,
        scene::shapes::{self, Hero, Style},
    },
};

pub const INK: Color = Color::srgb_u8(19, 15, 15);
pub const PANEL: Color = Color::srgb_u8(30, 26, 26);
pub const SLOT: Color = Color::srgb_u8(58, 50, 47);
/// Bronze, for the borders of what is not chosen.
pub const EDGE: Color = Color::srgb_u8(164, 130, 90);
pub const GOLD: Color = Color::srgb_u8(252, 194, 88);
pub const FAME: Color = Color::srgb_u8(204, 160, 255);
pub const TEXT: Color = Color::srgb_u8(242, 233, 219);
pub const MUTED: Color = Color::srgb_u8(182, 169, 152);
pub const RED: Color = Color::srgb_u8(222, 62, 48);
pub const GREEN: Color = Color::srgb_u8(110, 198, 62);
/// Everything about the animals.
pub const SADDLE: Color = Color::srgb_u8(196, 122, 58);
pub const BUFF: Color = Color::srgb_u8(140, 215, 255);
pub const DEBUFF: Color = Color::srgb_u8(222, 150, 255);

/// The colors that a guild, a role or a tab of the vault can have, in the order
/// of their number: white-grey, red, orange, gold, green, cyan, blue, violet.
/// These are for words, and are read on the dark iron of both themes.
pub const TAB_COLORS: [Color; 8] = [
    Color::srgb_u8(214, 208, 220),
    Color::srgb_u8(255, 132, 132),
    Color::srgb_u8(255, 164, 92),
    Color::srgb_u8(255, 200, 74),
    Color::srgb_u8(134, 218, 120),
    Color::srgb_u8(96, 216, 222),
    Color::srgb_u8(141, 184, 255),
    Color::srgb_u8(200, 164, 255),
];
/// The same colors, deeper: for a chip with white words or an icon on it.
pub const TAB_FILLS: [Color; 8] = [
    Color::srgb_u8(141, 135, 148),
    Color::srgb_u8(200, 65, 75),
    Color::srgb_u8(207, 112, 48),
    Color::srgb_u8(185, 138, 29),
    Color::srgb_u8(63, 155, 70),
    Color::srgb_u8(44, 154, 160),
    Color::srgb_u8(63, 120, 214),
    Color::srgb_u8(141, 85, 201),
];

/// Side of the icon of a spell.
pub const ICON: f32 = 54.0;

/// Just enough for the eight columns of the bag and the frame.
const SIDEBAR_WIDTH: f32 = 460.0;
const SIDEBAR_TOP: f32 = 86.0;
/// Under the two lines of our effects, which stay in sight.
const LEFT_SIDEBAR_TOP: f32 = 134.0;
const SIDEBAR_EDGE: f32 = 14.0;

fn dialog(
    commands: &mut Commands,
    marker: impl Component,
    draw: impl FnOnce(&mut ChildSpawnerCommands),
) {
    commands
        .spawn((
            marker,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.65)),
            GlobalZIndex(15),
            DespawnOnExit(crate::state::AppState::Playing),
        ))
        .with_children(|screen| {
            screen
                .spawn(panel(Node {
                    width: px(460),
                    max_width: percent(92),
                    row_gap: px(12),
                    ..default()
                }))
                .with_children(draw);
        });
}

fn left_sidebar() -> Node {
    Node {
        position_type: PositionType::Absolute,
        left: px(SIDEBAR_EDGE),
        top: px(LEFT_SIDEBAR_TOP),
        bottom: px(SIDEBAR_EDGE),
        width: px(SIDEBAR_WIDTH),
        ..default()
    }
}

pub struct InterfacePlugin;

impl Plugin for InterfacePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<skin::Metal>().add_systems(
            PostUpdate,
            // The skin is chosen first: it leaves alone who has corners of its own.
            (
                (skin::choose, skin::dress, skin::light_up).chain(),
                (style::apply, style::round_corners).after(skin::choose),
            )
                .before(bevy::ui::UiSystems::Prepare),
        );
        app.add_plugins((
            companions::CompanionsPlugin,
            death::DeathPlugin,
            dungeon::DungeonInterfacePlugin,
            gains::GainsPlugin,
            mail::MailPlugin,
            friends::FriendsPlugin,
            inspect::InspectPlugin,
            siege::SiegeInterfacePlugin,
            guild::GuildInterfacePlugin,
            speed::SpeedPlugin,
            waypoint::WaypointPlugin,
        ));
        app.add_message::<Pressed>().add_plugins((
            menu::MenuPlugin,
            login::LoginPlugin,
            hud::HudPlugin,
            badges::BadgesPlugin,
            stats::StatsPlugin,
            statuses::StatusesPlugin,
            inventory::InventoryPlugin,
            (
                runic::RunicUiPlugin,
                crafting::CraftingPlugin,
                market::MarketPlugin,
                services::ServicesPlugin,
            ),
            settings::SettingsWindowPlugin,
            chat::ChatPlugin,
            party::PartyPlugin,
            battle::BattleInterfacePlugin,
            lobby::LobbyPlugin,
            scoreboard::ScoreboardPlugin,
            (minimap::MinimapPlugin, world_map::WorldMapPlugin),
        ));
    }
}

/// A button of the interface was pressed.
#[derive(Message, Clone, Copy, Debug)]
pub struct Pressed;

/// A button that lights up under the mouse and does something when clicked.
#[derive(Component, Clone, Copy)]
pub struct Paint(pub Color);

/// Adds to an entity the look and the sound of every button.
pub fn button(entity: &mut EntityCommands, color: Color) {
    entity
        .insert((Paint(color), BackgroundColor(color)))
        .observe(|over: On<PointerOver>, mut buttons: Buttons| {
            if let Ok((paint, mut color)) = buttons.get_mut(over.event_target()) {
                color.0 = paint.0.lighter(0.1);
            }
        })
        .observe(|out: On<PointerOut>, mut buttons: Buttons| {
            if let Ok((paint, mut color)) = buttons.get_mut(out.event_target()) {
                color.0 = paint.0;
            }
        })
        .observe(|_: On<PointerClick>, mut pressed: MessageWriter<Pressed>| {
            pressed.write(Pressed);
        });
}

type Buttons<'w, 's> = Query<'w, 's, (&'static Paint, &'static mut BackgroundColor)>;

/// Text that never gets in the way of the mouse.
pub fn label(atlas: &Atlas, text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        atlas.interface_font(size),
        TextColor(color),
        TextShadow {
            offset: Vec2::new(0.0, 2.0),
            color: INK.with_alpha(0.8),
        },
        Pickable::IGNORE,
    )
}

/// Who a person looks like with this weapon in the hands, as in the world.
fn hero_of(weapon: Option<Item>) -> Hero {
    let style = weapon.and_then(|weapon| shapes::weapon(weapon.id));
    let rune = weapon.and_then(|weapon| weapon.active_rune());
    Hero::of(rune, style.map_or(Style::Sabre, |(_, style)| style))
}

/// Frame around a group of controls.
pub fn panel(node: Node) -> impl Bundle {
    framed(node, style::Surface::Frame)
}

fn framed(node: Node, surface: style::Surface) -> impl Bundle {
    (
        Node {
            border: px(2).all(),
            padding: UiRect::axes(px(18), px(20)),
            flex_direction: FlexDirection::Column,
            row_gap: px(8),
            ..node
        },
        BackgroundColor(PANEL),
        BackgroundGradient::default(),
        surface.shadow(),
        surface,
    )
}

/// Something to click, as large as what is put inside.
pub fn button_frame(color: Color) -> impl Bundle {
    (
        Node {
            border: px(2).all(),
            padding: UiRect::axes(px(12), px(2)),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        BackgroundColor(color),
        BorderColor::all(EDGE),
    )
}

/// A small button with a word in it.
pub fn text_button<'a>(
    parent: &'a mut ChildSpawnerCommands,
    atlas: &Atlas,
    text: &str,
    color: Color,
) -> EntityCommands<'a> {
    let mut entity = parent.spawn((
        button_frame(color),
        children![label(atlas, text, 20.0, TEXT)],
    ));
    button(&mut entity, color);
    if color == SLOT {
        entity.insert(style::Surface::Button);
    }
    entity
}

const WINDOW_RIGHT: f32 = minimap::WIDTH + 24.0;

/// Where the large windows are: beside the map of the corner, which stays
/// readable, and above the spells.
pub fn window_place() -> Node {
    Node {
        position_type: PositionType::Absolute,
        right: px(WINDOW_RIGHT),
        top: px(0),
        bottom: px(70),
        align_items: AlignItems::Center,
        column_gap: px(8),
        ..default()
    }
}

/// Moves with the wheel what a node cannot show whole.
pub fn scroll(event: On<PointerScroll>, mut lists: Query<(&ComputedNode, &mut ScrollPosition)>) {
    if let Ok((node, mut position)) = lists.get_mut(event.event_target()) {
        let end = (node.content_size().y - node.size().y) * node.inverse_scale_factor();
        let step = match event.unit {
            MouseScrollUnit::Line => 48.0,
            MouseScrollUnit::Pixel => 1.0,
        };
        position.0.y = (position.0.y - event.y * step).clamp(0.0, end.max(0.0));
    }
}

/// "12.500 Gold".
pub fn gold_text(gold: u64) -> String {
    number_text(gold) + " Gold"
}

/// "12.500", as every large number is written in Italian.
pub fn number_text(number: u64) -> String {
    let digits = number.to_string();
    let mut text = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index).is_multiple_of(3) {
            text.push('.');
        }
        text.push(digit);
    }
    text
}

/// Changes a text only when needed, to avoid laying it out again.
pub fn set_text(text: &mut Mut<Text>, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}

pub fn shown(is_shown: bool) -> Visibility {
    if is_shown {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    }
}
