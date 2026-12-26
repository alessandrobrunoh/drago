//! What makes the game more comfortable, without changing its rules.

use drago_client::{
    keys::{Action, Keys},
    ui::settings::Tab,
};

use super::*;

const SCREEN: Vec2 = Vec2::new(1280.0, 720.0);

/// The biggest thing with a color around an entity, screens excluded.
fn window_around(game: &Game, inside: Entity) -> Rect {
    let mut window = area(game, inside);
    let mut entity = inside;
    while game.has::<ChildOf>(entity) {
        entity = game.get::<ChildOf>(entity).parent();
        let place = area(game, entity);
        if game.has::<BackgroundColor>(entity) && place.width() < SCREEN.x {
            window = window.union(place);
        }
    }
    window
}

#[test]
fn every_tab_of_the_settings_fits() {
    let mut game = start_online();
    game.press(KeyCode::Escape);
    for (tab, name, inside) in [
        (Tab::Game, "Gioco", "Mira assistita"),
        (Tab::Keys, "Tasti", "Ripristina"),
        (Tab::Screen, "Audio e schermo", "Volume della musica"),
    ] {
        click_word(&mut game, name);
        game.steps(3);
        assert_eq!(game.resource::<SettingsWindow>().tab, tab);
        for text in [inside, "Torna al menu", "Impostazioni"] {
            let entity = text_entity(&mut game, text);
            let window = window_around(&game, entity);
            let screen = Rect::from_corners(Vec2::ZERO, SCREEN);
            assert!(
                screen.contains(window.min) && screen.contains(window.max),
                "{name}: {window:?}"
            );
            assert!(is_seen(&mut game, text), "{name}: {text}");
        }
    }
}

#[test]
fn a_key_is_changed_and_every_text_knows_it() {
    let mut game = start_playing();
    assert!(game.shows("I: inventario"));
    game.press(KeyCode::Escape);
    game.click_text("Tasti");
    game.steps(3);

    // Escape gives up the choice, and leaves the window open.
    click_word(&mut game, "I");
    assert_eq!(game.resource::<SettingsWindow>().waiting, Some(Action::Bag));
    game.press(KeyCode::Escape);
    assert_eq!(game.resource::<SettingsWindow>().waiting, None);
    assert!(game.resource::<SettingsWindow>().is_open);
    assert_eq!(game.resource::<Settings>().keys, Keys::default());

    // A key that cannot be chosen says so, and the next one is still for it.
    click_word(&mut game, "I");
    game.press(KeyCode::Enter);
    assert!(game.shows("Questo tasto non si può usare"));
    game.press(KeyCode::KeyQ);
    game.steps(3);
    let keys = game.resource::<Settings>().keys;
    assert_eq!(keys.of(Action::Bag), KeyCode::KeyQ);
    assert_eq!(keys.of(Action::Spell(SpellKey::Q)), KeyCode::KeyI);
    assert!(!game.resource::<InventoryWindow>().is_open);
    game.press(KeyCode::Escape);
    assert!(!game.resource::<SettingsWindow>().is_open);
    assert!(game.shows("Q: inventario"));

    // They do what they say.
    game.press(KeyCode::KeyI);
    assert!(!game.resource::<InventoryWindow>().is_open);
    game.seconds(0.5);
    let player = game.player();
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::Thrust));
    game.press(KeyCode::KeyQ);
    assert!(game.resource::<InventoryWindow>().is_open);
    game.press(KeyCode::KeyQ);

    game.press(KeyCode::Escape);
    game.click_text("Ripristina");
    assert_eq!(game.resource::<Settings>().keys, Keys::default());
}

#[test]
fn the_distance_of_the_camera_is_remembered_after_the_last_notch() {
    let mut game = start_playing();
    let spot = game.on_screen(START + Vec2::X * 3.0);
    game.point(spot);
    game.wheel(2);
    assert_eq!(game.resource::<Settings>().zoom, 0, "not at every notch");
    game.seconds(1.5);
    assert_eq!(game.resource::<Settings>().zoom, 2);
}

#[test]
fn frames_per_second_are_shown_only_when_asked() {
    let mut game = start_playing();
    game.seconds(1.0);
    assert!(!game.shows("FPS"));
    game.resource_mut::<Settings>().shows_speed = true;
    game.seconds(1.0);
    assert!(game.shows("FPS") && !game.shows("ping"));
    game.app.world_mut().insert_resource(Online);
    game.seconds(1.0);
    assert!(game.shows("ping"));
}
