//! The window of the markets: the items on the left, the prices of the chosen one
//! on the right, and what the player has there already.
//!
//! Only the players fill a market: who buys sees nothing until somebody sells.
//! Who sells starts from the own bag. The whole list of the items is only for
//! who asks for one.
//!
//! It is open while the player stands at a merchant, and it is built again
//! whenever something changes. Each button holds the request with the numbers
//! that were on the screen: nobody confirms something else.

mod bag;
mod detail;
mod list;
mod orders;

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

use super::{
    EDGE, GOLD, GREEN, MUTED, RED, SLOT, TEXT, button, button_frame, chat, gold_text,
    inventory::{self, InventoryWindow},
    item_card, label, panel,
    style::{Surface, heading},
    text_button, window_place,
};
use crate::{
    actors::player::PlayerCommand,
    config::{HIGHEST_PRICE, ORDER_PIECES},
    gold::Gold,
    items::{
        catalog::{ItemId, MarketId, NpcId, Slot},
        crafting::AtCrafter,
        inventory::{Inventory, Item},
    },
    market::{
        Detail, MarketCommand, MarketNews, MarketPage, Own, Quote,
        fees::Rate,
        trade::{Receipt, Refusal},
    },
    net::Online,
    online::LocalPlayer,
    render::{
        DrawSet,
        atlas::{Atlas, Sheet, item_icon},
    },
    state::AppState,
    world::grid::Map,
};
pub use bag::BagSlot;
use detail::DetailList;
use list::ItemList;

/// In a taller screen the window does not grow any more.
const HEIGHT: f32 = 640.0;
const LEFT_WIDTH: f32 = 440.0;
const RIGHT_WIDTH: f32 = 440.0;
/// Side of the small icons: their 18 pixels at twice their size.
const SMALL_ICON: f32 = 36.0;
const LONGEST_SEARCH: usize = 24;
/// Seconds before asking again for an item whose prices did not arrive.
const ASK_AGAIN: f32 = 1.0;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Tab {
    /// What the others sell.
    #[default]
    Buy,
    /// What the player has in the bag.
    Sell,
    /// Every item, to offer a price for it.
    Request,
    Orders,
    Collect,
}

/// The two ways to sell.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// To who already offers a price.
    Now,
    /// At a price of one's own, waiting for somebody.
    Order,
}

/// Where the keyboard writes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Field {
    Search,
    Count,
    Price,
}

/// Kinds of items to show in the list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Family {
    #[default]
    All,
    Worn(Slot),
    Materials,
}

impl Family {
    fn name(self) -> &'static str {
        match self {
            Self::All => "Tutti",
            Self::Worn(slot) => slot.name(),
            Self::Materials => "Materiale",
        }
    }

    fn has(self, item: ItemId) -> bool {
        match self {
            Self::All => true,
            Self::Worn(slot) => item.def().slot == Some(slot),
            Self::Materials => item.def().is_material(),
        }
    }

    fn next(self) -> Self {
        let mut all = [Self::All, Self::Materials]
            .into_iter()
            .chain(Slot::ALL.map(Self::Worn))
            .cycle();
        all.find(|family| *family == self);
        all.next().unwrap_or_default()
    }
}

/// The open item.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Choice {
    kind: ItemId,
    /// Where it is in the bag, for who sells something that does not stack.
    slot: Option<u8>,
}

/// What the player chose and wrote. It starts again at every opening.
#[derive(Resource, Debug)]
pub struct MarketWindow {
    tab: Tab,
    field: Option<Field>,
    search: String,
    family: Family,
    tier: Option<u8>,
    choice: Option<Choice>,
    /// How to sell it, once the player decides.
    way: Option<Way>,
    /// First of the single pieces on the screen.
    from: u32,
    count: String,
    price: String,
}

impl Default for MarketWindow {
    fn default() -> Self {
        Self {
            tab: Tab::default(),
            field: None,
            search: String::new(),
            family: Family::default(),
            tier: None,
            choice: None,
            way: None,
            from: 0,
            count: "1".to_owned(),
            price: String::new(),
        }
    }
}

impl MarketWindow {
    /// Whether the keyboard is for this window only.
    pub fn is_writing(&self) -> bool {
        self.field.is_some()
    }

    fn open_tab(&mut self, tab: Tab) {
        self.tab = tab;
        self.choose(None);
    }

    fn choose(&mut self, choice: Option<Choice>) {
        self.choice = choice;
        self.way = None;
        self.field = None;
        self.from = 0;
        self.count = "1".to_owned();
        self.price.clear();
    }

    /// Pieces that the player wrote. Nothing written is zero.
    fn count(&self) -> u16 {
        self.count.parse().unwrap_or(0).min(ORDER_PIECES)
    }

    fn set_count(&mut self, count: u32) {
        self.count = count.clamp(1, ORDER_PIECES.into()).to_string();
    }

    fn price(&self) -> u32 {
        self.price.parse().unwrap_or(0).min(HIGHEST_PRICE)
    }

    fn write(&mut self, typed: &str) {
        let (text, longest, is_number) = match self.field {
            Some(Field::Search) => (&mut self.search, LONGEST_SEARCH, false),
            Some(Field::Count) => (&mut self.count, digits(ORDER_PIECES.into()), true),
            Some(Field::Price) => (&mut self.price, digits(HIGHEST_PRICE), true),
            None => return,
        };
        let room = longest.saturating_sub(text.chars().count());
        let is_good = |letter: &char| {
            if is_number {
                letter.is_ascii_digit()
            } else {
                !letter.is_control()
            }
        };
        text.extend(typed.chars().filter(is_good).take(room));
    }

    fn erase(&mut self) {
        match self.field {
            Some(Field::Search) => self.search.pop(),
            Some(Field::Count) => self.count.pop(),
            Some(Field::Price) => self.price.pop(),
            None => None,
        };
    }
}

fn digits(number: u32) -> usize {
    number.to_string().len()
}

/// What the server said about the market where the player is.
#[derive(Resource, Debug, Default)]
struct Received {
    npc: Option<NpcId>,
    quotes: Vec<Quote>,
    detail: Option<Detail>,
    own: Own,
    /// How the last request went.
    answer: Option<Result<Receipt, Refusal>>,
}

#[derive(Component)]
struct Counter;

/// Where the card of the item under the mouse appears, and the line that it is
/// about.
#[derive(Component)]
struct CardPlace(Option<Entity>);

pub struct MarketPlugin;

impl Plugin for MarketPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<MarketWindow>()
            .init_resource::<Received>()
            .add_systems(
                Update,
                (
                    open_or_close,
                    receive,
                    write,
                    ask_prices,
                    rebuild,
                    fit_counter,
                )
                    .chain()
                    .after(DrawSet::Input)
                    .after(inventory::use_keys)
                    // The key that leaves a field must not open the chat.
                    .after(chat::write)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

/// Keep both columns beside the minimap, even after a resize. The layout
/// width is measured before the transform, so scaling cannot feed back.
fn fit_counter(
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    counter: Single<(&ComputedNode, &mut UiTransform), With<Counter>>,
) {
    let (node, mut transform) = counter.into_inner();
    let width = node.size().x;
    if width == 0.0 {
        return;
    }
    let reserved = super::WINDOW_RIGHT / node.inverse_scale_factor();
    let available = window.physical_width() as f32 - reserved - 1.0;
    let scale = (available / width).clamp(0.0, 1.0);
    // Scale around the right edge rather than the centre.
    transform.set_if_neq(UiTransform {
        scale: Vec2::splat(scale),
        translation: Val2::percent(50.0 * (1.0 - scale), 0.0),
        ..default()
    });
}

fn forget(mut window: ResMut<MarketWindow>, mut received: ResMut<Received>) {
    *window = MarketWindow::default();
    *received = Received::default();
}

/// The merchant with whom the player is talking.
fn merchant(at: Option<&AtCrafter>) -> Option<(NpcId, MarketId)> {
    let npc = at?.0;
    Some((npc, npc.def().opens?))
}

/// What arrived is kept when a merchant is found: it may be here before the news
/// that the player is there.
fn open_or_close(
    player: Single<Option<&AtCrafter>, With<LocalPlayer>>,
    mut last: Local<Option<NpcId>>,
    mut window: ResMut<MarketWindow>,
    mut received: ResMut<Received>,
) {
    let npc = merchant(*player).map(|(npc, _)| npc);
    if *last == npc {
        return;
    }
    *last = npc;
    *window = MarketWindow::default();
    if npc.is_none() {
        *received = Received::default();
    }
}

fn receive(mut news: MessageReader<MarketNews>, mut received: ResMut<Received>) {
    for MarketNews { npc, page } in news.read().cloned() {
        if received.npc != Some(npc) {
            *received = Received {
                npc: Some(npc),
                ..default()
            };
        }
        match page {
            MarketPage::Quotes(quotes) => received.quotes = quotes,
            MarketPage::Detail(detail) => received.detail = Some(detail),
            MarketPage::Own(own) => received.own = own,
            MarketPage::Answer(answer) => received.answer = Some(answer),
        }
    }
}

fn write(
    mut keys: MessageReader<KeyboardInput>,
    held: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    mut window: ResMut<MarketWindow>,
) {
    if window.field.is_none() {
        keys.clear();
        return;
    }
    // A click anywhere leaves the field. On a field, it enters again when the
    // button is let go.
    if mouse.just_pressed(MouseButton::Left) && mouse.pressed(MouseButton::Left) {
        window.field = None;
        keys.clear();
        return;
    }
    let is_shortcut = held.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    for key in keys.read().filter(|key| key.state.is_pressed()) {
        match key.logical_key {
            Key::Enter | Key::Escape => window.field = None,
            Key::Tab => {
                window.field = match window.field {
                    Some(Field::Count) => Some(Field::Price),
                    Some(Field::Price) => Some(Field::Count),
                    other => other,
                }
            }
            Key::Backspace => window.erase(),
            _ if is_shortcut => {}
            _ => window.write(key.text.as_deref().unwrap_or_default()),
        }
    }
}

/// Asks for the prices of the open item, until they are here.
fn ask_prices(
    time: Res<Time>,
    player: Single<Option<&AtCrafter>, With<LocalPlayer>>,
    window: Res<MarketWindow>,
    received: Res<Received>,
    mut last: Local<Option<(NpcId, ItemId, u32, f32)>>,
    mut requests: MessageWriter<MarketCommand>,
) {
    let (Some((npc, _)), Some(choice)) = (merchant(*player), window.choice) else {
        *last = None;
        return;
    };
    let (kind, from) = (choice.kind, window.from);
    let is_here = received.npc == Some(npc)
        && received
            .detail
            .as_ref()
            .is_some_and(|detail| detail.kind == kind && detail.from == from);
    if is_here {
        return;
    }
    let now = time.elapsed_secs();
    let is_asked = last.is_some_and(|(at, item, first, when)| {
        (at, item, first) == (npc, kind, from) && now - when < ASK_AGAIN
    });
    if !is_asked {
        *last = Some((npc, kind, from, now));
        requests.write(MarketCommand::Look {
            kind: Some(kind),
            from,
        });
    }
}

type Trader = (
    Ref<'static, Inventory>,
    Ref<'static, Gold>,
    Option<&'static AtCrafter>,
);

/// Where the player had moved the lists.
type Lists<'w, 's, T> = Query<'w, 's, &'static ScrollPosition, With<T>>;

fn rebuild(
    mut commands: Commands,
    (atlas, map): (Res<Atlas>, Res<Map>),
    mouse: Res<ButtonInput<MouseButton>>,
    (window, received): (Res<MarketWindow>, Res<Received>),
    bag: Res<InventoryWindow>,
    online: Option<Res<Online>>,
    player: Single<Trader, With<LocalPlayer>>,
    (mut last, mut is_stale): (Local<Option<NpcId>>, Local<bool>),
    mut last_choice: Local<(Tab, Option<Choice>)>,
    (items, details): (Lists<ItemList>, Lists<DetailList>),
    drawn: Query<Entity, With<Counter>>,
) {
    let (inventory, gold, at) = player.into_inner();
    let open = merchant(at).filter(|_| !bag.is_open);
    let npc = open.map(|(npc, _)| npc);
    *is_stale |= window.is_changed() || received.is_changed();
    *is_stale |= inventory.is_changed() || gold.is_changed();
    // Prices change at any moment: what the mouse is pressing must still be there
    // when it is let go.
    let is_busy = mouse.pressed(MouseButton::Left);
    if *last == npc && (!*is_stale || is_busy || npc.is_none()) {
        return;
    }
    *is_stale = false;
    *last = npc;
    let choice = (window.tab, window.choice);
    let is_same_tab = last_choice.0 == choice.0;
    let is_same_item = *last_choice == choice;
    *last_choice = choice;
    let list_at = items.iter().next().filter(|_| is_same_tab);
    let detail_at = details.iter().next().filter(|_| is_same_item);
    let (list_at, detail_at) = (
        list_at.cloned().unwrap_or_default(),
        detail_at.cloned().unwrap_or_default(),
    );
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let Some((npc, market)) = open else {
        return;
    };
    let nothing = Received::default();
    let view = View {
        atlas: &atlas,
        window: &window,
        received: if received.npc == Some(npc) {
            &received
        } else {
            &nothing
        },
        inventory: &inventory,
        gold: *gold,
        npc,
        market,
        merchant_rate: map
            .city
            .map_or(Rate::default(), |city| Rate::of_merchant(&city, npc)),
    };
    commands
        .spawn((
            Counter,
            window_place(),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|place| {
            place
                .spawn(panel(Node {
                    height: percent(100),
                    max_height: px(HEIGHT),
                    ..default()
                }))
                .with_children(|panel| {
                    view.header(panel);
                    if online.is_none() {
                        let text = "Il mercato esiste solo nel mondo condiviso";
                        panel.spawn(label(&atlas, text, 24.0, TEXT));
                        return;
                    }
                    view.tabs(panel);
                    view.body(panel, list_at, detail_at);
                    view.answer(panel);
                });
        });
}

/// What is needed to draw the window.
struct View<'a> {
    atlas: &'a Atlas,
    window: &'a MarketWindow,
    received: &'a Received,
    inventory: &'a Inventory,
    gold: Gold,
    npc: NpcId,
    market: MarketId,
    /// What this merchant adds to the fee of the market.
    merchant_rate: Rate,
}

impl View<'_> {
    /// What the market and the merchant ask together for a sale.
    fn sale_rate(&self) -> Rate {
        Rate::of_sales(self.market) + self.merchant_rate
    }

    fn header(&self, parent: &mut ChildSpawnerCommands) {
        parent
            .spawn((line(14.0), Pickable::IGNORE))
            .with_children(|header| {
                header.spawn(heading(self.atlas, self.market.def().name));
                header.spawn((
                    Node {
                        flex_grow: 1.0,
                        ..default()
                    },
                    label(self.atlas, self.npc.def().name, 21.0, TEXT),
                ));
                header.spawn(label(self.atlas, gold_text(self.gold.0), 26.0, GOLD));
                text_button(header, self.atlas, "X", SLOT).observe(
                    |_: On<PointerClick>, mut orders: MessageWriter<PlayerCommand>| {
                        orders.write(PlayerCommand::CloseCrafter);
                    },
                );
            });
    }

    fn tabs(&self, parent: &mut ChildSpawnerCommands) {
        let own = &self.received.own;
        let with_count = |name: &str, count: usize| match count {
            0 => name.to_owned(),
            count => format!("{name} {count}"),
        };
        let tabs = [
            (Tab::Buy, "Compra".to_owned()),
            (Tab::Sell, "Vendi".to_owned()),
            (Tab::Request, "Ordina".to_owned()),
            (Tab::Orders, with_count("I miei ordini", own.orders.len())),
            (Tab::Collect, with_count("Ritiri", own.stored.len())),
        ];
        parent
            .spawn((line(8.0), Pickable::IGNORE))
            .with_children(|row| {
                for (tab, name) in tabs {
                    self.tab_button(row, &name, tab == self.window.tab).observe(
                        move |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                            window.open_tab(tab);
                        },
                    );
                }
            });
    }

    fn tab_button<'a>(
        &self,
        row: &'a mut ChildSpawnerCommands,
        name: &str,
        active: bool,
    ) -> EntityCommands<'a> {
        let (surface, ink) = if active {
            (Surface::Ribbon, GOLD)
        } else {
            (Surface::Button, TEXT)
        };
        let mut tab = row.spawn((button_frame(SLOT), surface));
        tab.with_child(label(self.atlas, name, 21.0, ink));
        button(&mut tab, SLOT);
        tab
    }

    fn body(
        &self,
        parent: &mut ChildSpawnerCommands,
        list_at: ScrollPosition,
        detail_at: ScrollPosition,
    ) {
        parent
            .spawn((
                Node {
                    flex_grow: 1.0,
                    min_height: px(0),
                    column_gap: px(10),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|body| {
                match self.window.tab {
                    Tab::Buy | Tab::Request => {
                        self.items(body, list_at);
                        self.detail(body, detail_at);
                    }
                    Tab::Sell => {
                        self.bag(body, list_at);
                        self.detail(body, detail_at);
                    }
                    Tab::Orders => self.own_orders(body, list_at),
                    Tab::Collect => self.stored(body, list_at),
                }
                // Over the other side of the window, away from the mouse.
                let is_left = matches!(self.window.tab, Tab::Buy);
                body.spawn((
                    CardPlace(None),
                    Node {
                        position_type: PositionType::Absolute,
                        top: px(0),
                        left: if is_left { px(0) } else { auto() },
                        right: if is_left { auto() } else { px(0) },
                        ..default()
                    },
                    GlobalZIndex(1),
                    Pickable::IGNORE,
                ));
            });
    }

    /// How the last request went.
    fn answer(&self, parent: &mut ChildSpawnerCommands) {
        let (text, color) = match self.received.answer {
            Some(Ok(receipt)) => (done(receipt), GREEN.lighter(0.15)),
            Some(Err(refusal)) => (reason(refusal).to_owned(), RED.lighter(0.28)),
            None => ("Rotella: scorri".to_owned(), MUTED),
        };
        parent.spawn(label(self.atlas, text, 20.0, color));
    }

    fn icon(&self, parent: &mut ChildSpawnerCommands, item: ItemId) {
        parent.spawn((
            Node {
                width: px(SMALL_ICON),
                height: px(SMALL_ICON),
                flex_shrink: 0.0,
                ..default()
            },
            self.atlas.picture(Sheet::Effects, item_icon(item)),
            Pickable::IGNORE,
        ));
    }

    /// A button that makes a request, or that is off.
    fn ask(&self, parent: &mut ChildSpawnerCommands, text: &str, command: Option<MarketCommand>) {
        let (color, ink) = if command.is_some() {
            (RED, TEXT)
        } else {
            (SLOT, MUTED)
        };
        let mut entity = parent.spawn((button_frame(color), Surface::Trim));
        entity.with_child(label(self.atlas, text, 21.0, ink));
        let Some(command) = command else {
            return;
        };
        button(&mut entity, color);
        entity.observe(
            move |click: On<PointerClick>, mut requests: MessageWriter<MarketCommand>| {
                if click.button == PointerButton::Primary {
                    requests.write(command);
                }
            },
        );
    }

    /// Somewhere to write.
    fn field(&self, parent: &mut ChildSpawnerCommands, field: Field, width: f32) {
        let text = match field {
            Field::Search => &self.window.search,
            Field::Count => &self.window.count,
            Field::Price => &self.window.price,
        };
        let is_active = self.window.field == Some(field);
        let cursor = if is_active { "_" } else { "" };
        parent
            .spawn((
                Node {
                    width: px(width),
                    height: px(34),
                    border: px(2).all(),
                    padding: px(8).horizontal(),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                BackgroundColor(super::INK),
                Surface::Trim,
                BorderColor::all(if is_active { GOLD } else { EDGE }),
            ))
            .with_child(label(self.atlas, format!("{text}{cursor}"), 21.0, TEXT))
            .observe(
                move |_: On<PointerClick>, mut window: ResMut<MarketWindow>| {
                    window.field = Some(field);
                },
            );
    }
}

/// A row with things of different heights.
fn line(gap: f32) -> Node {
    Node {
        flex_shrink: 0.0,
        align_items: AlignItems::Center,
        column_gap: px(gap),
        ..default()
    }
}

/// While the mouse is over a line, the card of its item is on the screen.
fn show_card(entity: &mut EntityCommands, item: Item) {
    entity
        .observe(
            move |over: On<PointerOver>,
                  mut commands: Commands,
                  atlas: Res<Atlas>,
                  place: Single<(Entity, &mut CardPlace)>| {
                let (entity, mut place) = place.into_inner();
                place.0 = Some(over.event_target());
                commands
                    .entity(entity)
                    .despawn_children()
                    .with_children(|place| item_card::draw(place, &atlas, item, None));
            },
        )
        .observe(
            |out: On<PointerOut>,
             mut commands: Commands,
             place: Single<(Entity, &mut CardPlace)>| {
                let (entity, mut place) = place.into_inner();
                // The next line may have put its own card already.
                if place.0 == Some(out.event_target()) {
                    place.0 = None;
                    commands.entity(entity).despawn_children();
                }
            },
        );
}

fn done(receipt: Receipt) -> String {
    let mut parts = Vec::new();
    match (receipt.count, receipt.gold) {
        (0, 0) => {}
        (0, gold) => parts.push(format!("ti tornano {}", gold_text(gold))),
        (count, 0) => parts.push(format!("pezzi: {count}")),
        (count, gold) => parts.push(format!("pezzi: {count}, {}", gold_text(gold))),
    }
    if receipt.waiting > 0 {
        parts.push(format!("in attesa: {}", receipt.waiting));
    }
    if receipt.is_stored {
        parts.push("il resto è nei Ritiri".to_owned());
    }
    if parts.is_empty() {
        "Fatto".to_owned()
    } else {
        format!("Fatto: {}", parts.join(", "))
    }
}

fn reason(refusal: Refusal) -> &'static str {
    match refusal {
        Refusal::NotTradable => "Questo oggetto non si può vendere",
        Refusal::WrongNumbers => "Quantità o prezzo non validi",
        Refusal::Gone => "Non c'è più: i prezzi sono cambiati",
        Refusal::NoGold => "Non hai abbastanza Gold",
        Refusal::NoItem => "Non è più nella tua borsa",
        Refusal::NoPlace => "Hai troppi ordini e ritiri in questo mercato",
        Refusal::FullBag => "La borsa è piena",
        Refusal::NotAsNew => "Usato o con runa: puoi solo metterlo in vendita",
    }
}

/// "1,5%", written as in Italian.
fn percent_text(rate: Rate) -> String {
    let text = format!("{:.2}", rate.percentage());
    let text = text.trim_end_matches('0').trim_end_matches('.');
    text.replace('.', ",") + "%"
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentages_are_written_without_useless_digits() {
        for (rate, text) in [(300, "3%"), (150, "1,5%"), (471, "4,71%"), (0, "0%")] {
            assert_eq!(percent_text(Rate(rate)), text);
        }
    }

    #[test]
    fn only_digits_enter_a_number() {
        let mut window = MarketWindow {
            field: Some(Field::Count),
            count: String::new(),
            ..default()
        };
        window.write("1a2-3 45");
        assert_eq!(window.count(), 123);
        window.erase();
        assert_eq!(window.count(), 12);
    }

    #[test]
    fn the_families_come_back_to_the_first_one() {
        let mut family = Family::All;
        for _ in 0..Slot::ALL.len() + 2 {
            family = family.next();
        }
        assert_eq!(family, Family::All);
    }
}
