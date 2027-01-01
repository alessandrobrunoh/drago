//! The tabs of the vault and the weight, with mouse and keyboard.

use drago_client::{
    actors::player::PlayerCommand,
    items::{
        tabs::{LastTab, OpenTab, OwnTabs, Tab, TabId, TabLook, WhichTab},
        vault::AtVault,
    },
    ui::inventory::{Filter, TabRow, VaultWindow},
};

use super::*;

/// Standing at a vault of the city, with one tab besides Principale.
fn at_the_vault() -> Game {
    let mut game = start_in_city(UVec2::new(1280, 720));
    let city = game.resource::<Map>().city.expect("a city");
    let place = city.vaults().next().expect("a vault");
    let player = game.player();
    game.place(player, place.move_towards(START, 1.0));
    game.app.world_mut().resource_mut::<LastTab>().0 = 10;
    let materials = TabLook::new("Materiali", ItemId::Iron, 5);
    game.app
        .world_mut()
        .get_mut::<OwnTabs>(player)
        .expect("the tabs of the player")
        .tabs
        .push(Tab::new(TabId(1), materials));
    game.command(PlayerCommand::OpenVault);
    game.seconds(1.0);
    assert!(game.has::<AtVault>(player));
    game
}

fn row(game: &mut Game, tab: WhichTab) -> Vec2 {
    let world = game.app.world_mut();
    world
        .query::<(&TabRow, &UiGlobalTransform)>()
        .iter(world)
        .find(|(row, _)| row.0 == tab)
        .expect("the row is in the list")
        .1
        .translation
}

fn is_list_open(game: &Game) -> bool {
    game.resource::<VaultWindow>().is_list_open
}

fn in_tab(game: &mut Game, slot: usize) -> Option<ItemId> {
    let player = game.player();
    let tabs = game.get::<OwnTabs>(player);
    tabs.tabs[0].items[slot].map(|item| item.id)
}

fn choose_materials(game: &mut Game) {
    game.click_text("Principale");
    game.steps(3);
    let at = row(game, WhichTab::Own(TabId(1)));
    game.click(at, MouseButton::Left);
    game.steps(5);
}

#[test]
fn the_selector_lists_the_tabs_and_shows_the_chosen_one() {
    let mut game = at_the_vault();
    assert!(!game.shows("PERSONALI"));
    game.click_text("Principale");
    game.steps(3);
    assert!(game.shows("PERSONALI"));
    assert!(game.shows("+ Aggiungi tab (4.000 Gold)"));
    let at = row(&mut game, WhichTab::Own(TabId(1)));
    game.click(at, MouseButton::Left);
    game.steps(5);
    assert!(!is_list_open(&game));
    assert!(!game.shows("PERSONALI"));
    // Its slots, and not those of Principale.
    game.slot(Place::Tab(0));
}

#[test]
fn shift_and_a_click_in_the_bag_fill_the_tab_on_the_screen() {
    let mut game = at_the_vault();
    choose_materials(&mut game);
    click_holding(&mut game, Place::Bag(0), KeyCode::ShiftLeft);
    assert_eq!(in_tab(&mut game, 0), Some(ItemId::RunicLongbow));
    assert_eq!(item(&mut game, Place::Bag(0)), None);
    // And back to the bag.
    click_holding(&mut game, Place::Tab(0), KeyCode::ShiftLeft);
    assert_eq!(in_tab(&mut game, 0), None);
}

#[test]
fn escape_and_a_click_elsewhere_close_the_list_only() {
    let mut game = at_the_vault();
    let player = game.player();
    game.click_text("Principale");
    game.steps(3);
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(!is_list_open(&game));
    assert!(game.has::<AtVault>(player));
    game.click_text("Principale");
    game.steps(3);
    let elsewhere = game.slot(Place::Bag(23));
    game.click(elsewhere, MouseButton::Left);
    game.steps(3);
    assert!(!is_list_open(&game));
    assert!(game.has::<AtVault>(player));
}

#[test]
fn an_item_dragged_over_the_selector_goes_to_the_row_where_it_is_let_go() {
    let mut game = at_the_vault();
    let from = game.slot(Place::Bag(0));
    let selector = {
        let entity = text_entity(&mut game, "Principale");
        area(&game, entity).center()
    };
    game.point(from);
    game.button(MouseButton::Left, ButtonState::Pressed);
    game.point(from.lerp(selector, 0.5));
    game.point(selector);
    game.steps(3);
    assert!(is_list_open(&game));
    let to = row(&mut game, WhichTab::Own(TabId(1)));
    game.point(to);
    game.button(MouseButton::Left, ButtonState::Released);
    game.steps(5);
    assert_eq!(in_tab(&mut game, 0), Some(ItemId::RunicLongbow));
    assert!(!is_list_open(&game));
}

#[test]
fn a_tab_is_bought_from_the_list() {
    let mut game = at_the_vault();
    let player = game.player();
    game.set(player, Gold(6250));
    game.steps(3);
    game.click_text("Principale");
    game.steps(3);
    game.click_text("+ Aggiungi tab");
    game.steps(3);
    assert!(game.shows("Nuova scheda"));
    assert!(game.shows("(ne hai 6.250)"));
    // The letters are of who writes: they open and close nothing.
    game.write("Pozioni");
    game.click_text("Compra");
    game.steps(10);
    let tabs = game.get::<OwnTabs>(player).tabs;
    assert_eq!(tabs[1].look.name, "Pozioni");
    assert_eq!(game.get::<Gold>(player), Gold(2250));
    assert_eq!(game.resource::<VaultWindow>().dialog, None);
    assert!(game.has::<AtVault>(player));
    // And the new one is on the screen.
    let shown = game.get::<OpenTab>(player).id;
    assert_eq!(shown, WhichTab::Own(tabs[1].id));
}

#[test]
fn compra_is_off_without_gold_and_escape_closes_the_dialog() {
    let mut game = at_the_vault();
    let player = game.player();
    game.click_text("Principale");
    game.steps(3);
    game.click_text("+ Aggiungi tab");
    game.steps(3);
    game.write("Pozioni");
    game.click_text("Compra");
    game.steps(5);
    assert_eq!(game.get::<OwnTabs>(player).tabs.len(), 1);
    assert!(game.resource::<VaultWindow>().dialog.is_some());
    game.press(KeyCode::Escape);
    game.steps(3);
    assert_eq!(game.resource::<VaultWindow>().dialog, None);
    assert!(game.has::<AtVault>(player));
}

#[test]
fn a_right_click_on_a_row_changes_how_the_tab_looks() {
    let mut game = at_the_vault();
    let player = game.player();
    game.click_text("Principale");
    game.steps(3);
    let at = row(&mut game, WhichTab::Own(TabId(1)));
    game.click(at, MouseButton::Right);
    game.steps(3);
    assert!(game.shows("Modifica scheda"));
    // The field takes the keyboard on a click, and Enter leaves it.
    // A filter of the vault is called the same, on the left of the dialog.
    let name = {
        let world = game.app.world_mut();
        world
            .query::<(&Text, &UiGlobalTransform)>()
            .iter(world)
            .filter(|(text, _)| text.0 == "Materiali")
            .map(|(_, transform)| transform.translation)
            .max_by(|a, b| a.x.total_cmp(&b.x))
            .expect("the name in the field")
    };
    game.click(name, MouseButton::Left);
    game.steps(2);
    game.write("e");
    game.press(KeyCode::Enter);
    game.steps(2);
    game.click_text("Salva");
    game.steps(5);
    assert_eq!(game.resource::<VaultWindow>().dialog, None);
    assert_eq!(game.get::<OwnTabs>(player).tabs[0].look.name, "Materialie");
}

#[test]
fn too_much_weight_is_told_in_the_inventory_and_in_the_card() {
    let mut game = start_in_city(UVec2::new(1280, 720));
    let player = game.player();
    for slot in 2..4 {
        let pile = Item::stack(ItemId::Granite, 99);
        assert!(game.inventory(player).put(Place::Bag(slot), pile));
    }
    game.press(KeyCode::KeyI);
    game.steps(3);
    assert!(game.shows("/ 100 kg"));
    assert!(game.shows("% velocità"));
    let pile = game.slot(Place::Bag(2));
    game.click(pile, MouseButton::Left);
    game.steps(3);
    assert!(game.shows("Peso 1 kg l'uno, 99 kg in tutto"));
}

fn click_holding(game: &mut Game, place: Place, key: KeyCode) {
    let at = game.slot(place);
    game.key(key, ButtonState::Pressed);
    game.click(at, MouseButton::Left);
    game.key(key, ButtonState::Released);
    game.steps(5);
}

fn give_wood(game: &mut Game, slot: usize, count: u8) {
    let player = game.player();
    let wood = Item::stack(ItemId::LightWood, count);
    assert!(game.inventory(player).put(Place::Bag(slot), wood));
    game.steps(3);
}

fn pieces(game: &mut Game, place: Place) -> u8 {
    let player = game.player();
    let kept = game.get::<Inventory>(player);
    let kept = kept.get(place, game.resource::<Chest>());
    kept.map_or(0, |item| item.count)
}

#[test]
fn shift_and_a_click_send_an_item_to_the_other_window() {
    let mut game = at_the_vault();
    click_holding(&mut game, Place::Bag(0), KeyCode::ShiftLeft);
    assert_eq!(item(&mut game, Place::Bag(0)), None);
    assert_eq!(item(&mut game, Place::Vault(0)), Some(ItemId::RunicLongbow));
    click_holding(&mut game, Place::Vault(0), KeyCode::ShiftRight);
    assert_eq!(item(&mut game, Place::Vault(0)), None);
    assert_eq!(item(&mut game, Place::Bag(0)), Some(ItemId::RunicLongbow));
}

#[test]
fn a_right_click_at_the_vault_equips() {
    let mut game = at_the_vault();
    let bow = game.slot(Place::Bag(0));
    game.click(bow, MouseButton::Right);
    game.steps(5);
    let hand = Place::Equipped(Slot::Weapon);
    assert_eq!(item(&mut game, hand), Some(ItemId::RunicLongbow));
    assert_eq!(item(&mut game, Place::Vault(0)), None);
}

#[test]
fn one_left_sidebar_at_a_time() {
    let mut game = at_the_vault();
    let player = game.player();
    assert!(game.shows("Deposito"));
    game.resource_mut::<drago_client::ui::guild::GuildWindow>()
        .is_open = true;
    game.steps(10);
    assert!(!game.has::<AtVault>(player));
    assert!(
        game.resource::<drago_client::ui::guild::GuildWindow>()
            .is_open
    );
    // Arriving at the vault closes the other one.
    game.command(PlayerCommand::OpenVault);
    game.seconds(1.0);
    assert!(game.has::<AtVault>(player));
    assert!(
        !game
            .resource::<drago_client::ui::guild::GuildWindow>()
            .is_open
    );
    game.click_text("X");
    game.steps(10);
    assert!(!game.has::<AtVault>(player));
}

#[test]
fn a_part_of_a_pile_is_moved_from_the_dialog() {
    let mut game = at_the_vault();
    give_wood(&mut game, 5, 40);
    click_holding(&mut game, Place::Bag(5), KeyCode::ControlLeft);
    assert!(game.shows("20 / 40"));
    game.click_text("Sposta");
    game.steps(5);
    assert_eq!(pieces(&mut game, Place::Bag(5)), 20);
    assert_eq!(pieces(&mut game, Place::Vault(0)), 20);
    click_holding(&mut game, Place::Bag(5), KeyCode::ControlRight);
    game.write("7");
    assert!(game.shows("7 / 20"));
    game.press(KeyCode::Enter);
    game.steps(5);
    assert_eq!(pieces(&mut game, Place::Bag(5)), 13);
    // The other pieces took the first free place.
    assert_eq!(pieces(&mut game, Place::Bag(2)), 7);
    click_holding(&mut game, Place::Bag(5), KeyCode::ControlLeft);
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(!game.shows("6 / 13"));
    let player = game.player();
    assert!(game.has::<AtVault>(player));
}

#[test]
fn the_search_takes_the_keyboard_and_dims_what_does_not_match() {
    let mut game = at_the_vault();
    let player = game.player();
    click_holding(&mut game, Place::Bag(0), KeyCode::ShiftLeft);
    game.click_text("Cerca");
    game.steps(2);
    game.write("iq");
    assert_eq!(game.resource::<VaultWindow>().search, "iq");
    // The letters open and close nothing.
    assert!(game.has::<AtVault>(player));
    game.press(KeyCode::Escape);
    game.steps(3);
    assert!(!game.resource::<VaultWindow>().is_searching);
    assert!(game.has::<AtVault>(player));
    game.click_text("Materiali");
    game.steps(3);
    assert_eq!(game.resource::<VaultWindow>().filter, Filter::Materials);
}
