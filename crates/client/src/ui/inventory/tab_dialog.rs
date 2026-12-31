//! The dialog that buys a tab of the vault, or changes the name, the icon, the
//! color and the place of one.

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

use super::vault::{VaultWindow, find, off_button};
use crate::settings::{Settings, Theme};
use crate::{
    actors::player::PlayerCommand,
    config::TAB_NAME,
    gold::Gold,
    guilds::{OwnGuild, Permission},
    items::{
        catalog::ItemId,
        tabs::{TabList, TabLook, VaultCommand, WhichTab},
    },
    online::LocalPlayer,
    render::atlas::Atlas,
    state::AppState,
    ui::{
        GREEN, INK, SLOT, framed, gold_text, label,
        look_picker::{self, Look, Pick},
        style::{Surface, paper_muted, paper_text},
        text_button,
        weight::red_text,
    },
};

/// Seconds after which a purchase with no answer can be asked again.
const ANSWER_TIME: f32 = 2.0;

/// What the dialog is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Target {
    Buy { is_guild: bool },
    Edit(WhichTab),
}

/// What was chosen so far.
#[derive(Clone, Debug, PartialEq)]
pub struct TabDialog {
    pub target: Target,
    pub name: String,
    pub color: u8,
    pub icon: ItemId,
    /// The keyboard writes the name.
    pub is_writing: bool,
    /// The price when it opened, to say that it changed.
    first_price: u64,
    /// Asked and not yet answered.
    sent: Option<Sent>,
}

/// A purchase that was asked: what changes says how it went.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Sent {
    at: f32,
    price: u64,
    /// Gold and tabs of that moment.
    gold: u64,
    tabs: usize,
}

impl TabDialog {
    pub fn buy(is_guild: bool, price: u64) -> Self {
        Self {
            target: Target::Buy { is_guild },
            name: String::new(),
            color: 0,
            icon: ItemId::LightWood,
            is_writing: true,
            first_price: price,
            sent: None,
        }
    }

    pub fn edit(tab: WhichTab, look: &TabLook) -> Self {
        Self {
            target: Target::Edit(tab),
            name: look.name.clone(),
            color: look.color,
            icon: look.icon,
            is_writing: false,
            first_price: 0,
            sent: None,
        }
    }

    /// What the server is asked to show.
    pub fn look(&self) -> TabLook {
        TabLook::new(self.name.trim(), self.icon, self.color)
    }

    fn write(&mut self, typed: &str) {
        let room = TAB_NAME.saturating_sub(self.name.chars().count());
        let letters = typed.chars().filter(|letter| !letter.is_control());
        self.name.extend(letters.take(room));
    }
}

/// Covers the screen, so that clicks do not reach what is behind.
#[derive(Component)]
pub(super) struct Question;

/// What is on the screen of the dialog.
#[derive(Clone, PartialEq)]
pub(super) struct Page {
    dialog: TabDialog,
    gold: u64,
    /// Only for a purchase.
    price: Option<u64>,
    /// Whether it can go one place up, and one down.
    moves: (bool, bool),
    theme: Theme,
}

/// Writes the name while the field has the keyboard, until Enter or Tab. A click
/// does not leave it: drawing the dialog again under the mouse would lose it.
pub(super) fn write(
    mut keys: MessageReader<KeyboardInput>,
    held: Res<ButtonInput<KeyCode>>,
    mut window: ResMut<VaultWindow>,
) {
    if !window.is_writing() {
        keys.clear();
        return;
    }
    let Some(dialog) = window.dialog.as_mut() else {
        return;
    };
    let is_shortcut = held.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    for key in keys.read().filter(|key| key.state.is_pressed()) {
        match key.logical_key {
            Key::Enter | Key::Tab => dialog.is_writing = false,
            Key::Escape => {}
            Key::Backspace => {
                dialog.name.pop();
            }
            _ if is_shortcut => {}
            _ => dialog.write(key.text.as_deref().unwrap_or_default()),
        }
    }
}

/// Closes the dialog when the purchase has arrived, and shows the new tab, or
/// when what it is about is not there for this person any more.
pub(super) fn follow(
    time: Res<Time<Real>>,
    player: Single<(&Gold, Option<&TabList>), With<LocalPlayer>>,
    guild: Res<OwnGuild>,
    mut window: ResMut<VaultWindow>,
    mut orders: MessageWriter<PlayerCommand>,
) {
    let Some(dialog) = window.dialog.as_ref() else {
        return;
    };
    let (gold, list) = *player;
    let Some(list) = list else {
        return;
    };
    let mut bought = None;
    let (is_over, is_forgotten) = match dialog.target {
        Target::Buy { is_guild } => {
            let tabs = if is_guild { &list.guild } else { &list.own };
            // The new one is the last of its category.
            bought = dialog
                .sent
                .filter(|sent| tabs.len() > sent.tabs && funds(gold, &guild, is_guild) < sent.gold)
                .and_then(|_| tabs.last())
                .map(|info| info.id);
            let price = price_of(list, is_guild);
            // With no answer, or a new price, it can be asked again.
            let is_old = dialog.sent.is_some_and(|sent| {
                price != Some(sent.price) || time.elapsed_secs() - sent.at > ANSWER_TIME
            });
            (is_guild && price.is_none(), is_old)
        }
        Target::Edit(tab) => (!list.own.is_empty() && find(list, tab).is_none(), false),
    };
    if let Some(tab) = bought {
        window.dialog = None;
        window.ask_for(tab);
        orders.write(PlayerCommand::OpenTab(tab));
    } else if is_over {
        window.dialog = None;
    } else if is_forgotten && let Some(dialog) = window.dialog.as_mut() {
        dialog.sent = None;
    }
}

/// What one more tab costs now, if this person may buy it.
fn price_of(list: &TabList, is_guild: bool) -> Option<u64> {
    if is_guild {
        list.guild_price
    } else {
        Some(list.own_price)
    }
}

fn tabs_of(list: &TabList, is_guild: bool) -> usize {
    if is_guild {
        list.guild.len()
    } else {
        list.own.len()
    }
}

/// Principale stays first among one's own.
fn moves(list: &TabList, tab: WhichTab) -> (bool, bool) {
    let (tabs, first) = match tab {
        WhichTab::Main => return (false, false),
        WhichTab::Own(_) => (&list.own, 1),
        WhichTab::Guild(_) => (&list.guild, 0),
    };
    let Some(place) = tabs.iter().position(|info| info.id == tab) else {
        return (false, false);
    };
    (place > first, place + 1 < tabs.len())
}

fn funds(gold: &Gold, guild: &OwnGuild, is_guild: bool) -> u64 {
    if is_guild {
        guild.view.as_ref().map_or(0, |view| view.treasury)
    } else {
        gold.0
    }
}

pub(super) fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    settings: Res<Settings>,
    window: Res<VaultWindow>,
    guild: Res<OwnGuild>,
    player: Single<(&Gold, Option<&TabList>), With<LocalPlayer>>,
    mut shown: Local<Option<Page>>,
    drawn: Query<Entity, With<Question>>,
) {
    let (gold, list) = *player;
    let wanted = window.dialog.clone().map(|dialog| {
        let price = match dialog.target {
            Target::Buy { is_guild: true } => list.and_then(|list| list.guild_price),
            Target::Buy { is_guild: false } => list.map(|list| list.own_price),
            Target::Edit(_) => None,
        };
        let moves = match (dialog.target, list) {
            (Target::Edit(tab), Some(list)) => moves(list, tab),
            _ => (false, false),
        };
        let balance = funds(
            gold,
            &guild,
            matches!(dialog.target, Target::Buy { is_guild: true }),
        );
        Page {
            // Before the list arrives, the price is the one of the row.
            price: matches!(dialog.target, Target::Buy { .. })
                .then(|| price.unwrap_or(dialog.first_price)),
            dialog,
            gold: balance,
            moves,
            theme: settings.theme,
        }
    });
    if *shown == wanted && (wanted.is_none() || !drawn.is_empty()) {
        return;
    }
    shown.clone_from(&wanted);
    for entity in &drawn {
        commands.entity(entity).try_despawn();
    }
    if let Some(page) = wanted {
        spawn(&mut commands, &atlas, &page);
    }
}

fn spawn(commands: &mut Commands, atlas: &Atlas, page: &Page) {
    let dialog = &page.dialog;
    let title = match dialog.target {
        Target::Buy { is_guild: false } => "Nuova scheda",
        Target::Buy { is_guild: true } => "Nuova scheda di gilda",
        Target::Edit(_) => "Modifica scheda",
    };
    commands
        .spawn((
            Question,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.55)),
            GlobalZIndex(15),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen
                .spawn(framed(
                    Node {
                        width: px(448),
                        ..default()
                    },
                    Surface::Paper,
                ))
                .with_children(|panel| {
                    header(panel, atlas, title);
                    let look = Look {
                        name: &dialog.name,
                        color: dialog.color,
                        icon: dialog.icon,
                        is_writing: dialog.is_writing,
                        icon_title: "Icona",
                    };
                    look_picker::draw(panel, atlas, &look, wire);
                    footer(panel, atlas, page);
                });
        });
}

fn header(parent: &mut ChildSpawnerCommands, atlas: &Atlas, title: &str) {
    parent
        .spawn((
            Node {
                align_items: AlignItems::Center,
                padding: UiRect::axes(px(10), px(6)),
                ..default()
            },
            Surface::Ribbon,
            Pickable::IGNORE,
        ))
        .with_children(|header| {
            header.spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                label(atlas, title, 30.0, crate::ui::GOLD),
            ));
            text_button(header, atlas, "X", SLOT).observe(cancel);
        });
}

fn footer(parent: &mut ChildSpawnerCommands, atlas: &Atlas, page: &Page) {
    let dialog = &page.dialog;
    let missing = page.price.is_some_and(|price| price > page.gold);
    if let Some(price) = page.price
        && price != dialog.first_price
    {
        parent.spawn(red_text(atlas, "Il prezzo è cambiato", 18.0, page.theme));
    }
    parent
        .spawn((
            Node {
                align_items: AlignItems::Center,
                column_gap: px(8),
                margin: px(4).top(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            if let Some(price) = page.price {
                row.spawn((
                    paper_text(atlas, gold_text(price), 22.0),
                    TextLayout::no_wrap(),
                ));
                let had = format!("(ne hai {})", crate::ui::number_text(page.gold));
                row.spawn((paper_muted(atlas, had, 18.0), TextLayout::no_wrap()));
            }
            if matches!(dialog.target, Target::Edit(tab) if tab != WhichTab::Main) {
                let (is_up, is_down) = page.moves;
                for (word, up, is_on) in [("Su", true, is_up), ("Giù", false, is_down)] {
                    if is_on {
                        text_button(row, atlas, word, SLOT).observe(reorder(up));
                    } else {
                        off_button(row, atlas, word);
                    }
                }
            }
            row.spawn((
                Node {
                    flex_grow: 1.0,
                    ..default()
                },
                Pickable::IGNORE,
            ));
            text_button(row, atlas, "Annulla", SLOT).observe(cancel);
            let (word, is_waiting) = match dialog.target {
                Target::Buy { .. } => ("Compra", dialog.sent.is_some()),
                Target::Edit(_) => ("Salva", false),
            };
            if dialog.look().is_valid() && !missing && !is_waiting {
                text_button(row, atlas, word, GREEN.darker(0.08)).observe(accept);
            } else {
                off_button(row, atlas, word);
            }
        });
}

/// What a click on the pieces of the look does.
fn wire(entity: &mut EntityCommands, pick: Pick) {
    entity.observe(
        move |click: On<PointerClick>, mut window: ResMut<VaultWindow>| {
            if click.button != PointerButton::Primary {
                return;
            }
            let Some(dialog) = window.dialog.as_mut() else {
                return;
            };
            match pick {
                Pick::Name => dialog.is_writing = true,
                Pick::Color(color) => dialog.color = color,
                Pick::Icon(icon) => dialog.icon = icon,
            }
        },
    );
}

fn cancel(click: On<PointerClick>, mut window: ResMut<VaultWindow>) {
    if click.button == PointerButton::Primary {
        window.dialog = None;
    }
}

fn reorder(up: bool) -> impl Fn(On<PointerClick>, Res<VaultWindow>, MessageWriter<VaultCommand>) {
    move |click, window, mut asked| {
        if click.button == PointerButton::Primary
            && let Some(Target::Edit(tab)) = window.dialog.as_ref().map(|dialog| dialog.target)
        {
            asked.write(VaultCommand::Reorder { tab, up });
        }
    }
}

/// The server decides: the dialog only asks what it showed.
fn accept(
    click: On<PointerClick>,
    time: Res<Time<Real>>,
    player: Single<(&Gold, Option<&TabList>), With<LocalPlayer>>,
    guild: Res<OwnGuild>,
    mut window: ResMut<VaultWindow>,
    mut asked: MessageWriter<VaultCommand>,
) {
    if click.button != PointerButton::Primary {
        return;
    }
    let (gold, list) = *player;
    let Some(dialog) = window.dialog.as_mut() else {
        return;
    };
    let look = dialog.look();
    match dialog.target {
        Target::Buy { is_guild } => {
            let may_buy = !is_guild
                || list.is_some_and(|list| list.guild_price.is_some())
                || guild
                    .view
                    .as_ref()
                    .is_some_and(|view| view.has(Permission::BuyTabs));
            let price = list
                .and_then(|list| price_of(list, is_guild))
                .unwrap_or(dialog.first_price);
            let balance = funds(gold, &guild, is_guild);
            if may_buy && price <= balance && dialog.sent.is_none() {
                let tabs = list.map_or(0, |list| tabs_of(list, is_guild));
                dialog.sent = Some(Sent {
                    at: time.elapsed_secs(),
                    price,
                    gold: balance,
                    tabs,
                });
                asked.write(VaultCommand::Buy {
                    is_guild,
                    look,
                    price,
                });
            }
        }
        Target::Edit(tab) => {
            asked.write(VaultCommand::Edit { tab, look });
            window.dialog = None;
        }
    }
}
