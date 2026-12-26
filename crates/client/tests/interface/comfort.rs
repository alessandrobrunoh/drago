//! What makes the game more comfortable, without changing its rules.

use drago_client::{
    combat::{cast::Casting, damage::Dead},
    dungeons::masquerade::Guise,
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

/// The mouse over the body of who stands there.
fn point_at(game: &mut Game, place: Vec2) {
    let spot = game.on_screen(place) - Vec2::new(0.0, 30.0);
    game.point(spot);
}

#[test]
fn spells_go_to_who_is_selected() {
    let mut game = start_playing();
    game.resource_mut::<Settings>().cast_mode = CastMode::Click;
    let me = game.player();
    let selected = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.0);
    let pointed = game.dummy(ActorKind::Goblin, START - Vec2::X * 2.0);
    game.steps(3);
    game.resource_mut::<Selection>().0 = Some(selected);
    let away = START + Vec2::Y * 5.0;

    let aim_of = |game: &mut Game| {
        game.press(KeyCode::KeyQ);
        game.steps(1);
        let aim = game.get::<Casting>(me).aim;
        game.seconds(3.0);
        aim
    };
    let spot = game.on_screen(away);
    game.point(spot);
    assert_eq!(aim_of(&mut game).unit, Some(selected));
    // Whoever is right under the mouse comes first.
    point_at(&mut game, START - Vec2::X * 2.0);
    assert_eq!(aim_of(&mut game).unit, Some(pointed));

    // Towards it, for a spell that only has a direction.
    choose_slash(&mut game, me);
    game.point(spot);
    assert!(aim_of(&mut game).direction.dot(Vec2::X) > 0.99);
    game.resource_mut::<Settings>().aims_at_selected = false;
    assert!(aim_of(&mut game).direction.dot(Vec2::Y) > 0.9);
    game.resource_mut::<Settings>().aims_at_selected = true;
    // Too far for the blade: the mouse again.
    game.place(selected, START + Vec2::X * 6.0);
    game.steps(3);
    assert!(aim_of(&mut game).direction.dot(Vec2::Y) > 0.9);

    // Nobody dashes where they do not want to.
    game.place(selected, START + Vec2::X * 2.0);
    game.inventory(me)
        .choose_spell(Place::Equipped(Slot::Weapon), SpellId::Onslaught);
    game.steps(2);
    game.press(KeyCode::KeyW);
    game.seconds(1.0);
    let moved = game.get::<Position>(me).0 - START;
    assert!(moved.y > 2.0 && moved.x.abs() < 1.0, "{moved}");
}

#[test]
fn alt_and_the_key_of_a_spell_are_for_oneself() {
    let mut game = start_playing();
    game.resource_mut::<Settings>().cast_mode = CastMode::Confirm;
    let me = game.player();
    let friend = game.guest(7, START + Vec2::X * 2.0);
    game.set(me, Party(1));
    game.set(friend, Party(1));
    game.set_health(friend, 300.0);
    game.steps(3);
    game.resource_mut::<Selection>().0 = Some(friend);

    // The blow of the sword is only for enemies.
    game.key(KeyCode::AltLeft, ButtonState::Pressed);
    game.press(KeyCode::KeyQ);
    assert!(game.shows("Questa spell non si può usare su di te"));
    assert_eq!(game.resource::<Aiming>().0, None);
    game.key(KeyCode::AltLeft, ButtonState::Released);

    game.wield(me, 1);
    game.set_health(me, 300.0);
    game.key(KeyCode::AltLeft, ButtonState::Pressed);
    game.press(KeyCode::KeyQ);
    game.key(KeyCode::AltLeft, ButtonState::Released);
    // At once, whatever the way of casting.
    assert_eq!(game.resource::<Aiming>().0, None);
    game.seconds(1.0);
    assert!(game.health(me) > 300.0);
    assert_eq!(game.health(friend), 300.0);

    // Without it, the companion who is selected.
    game.seconds(8.0);
    game.resource_mut::<Settings>().cast_mode = CastMode::Click;
    let before = game.health(friend);
    game.press(KeyCode::KeyQ);
    game.seconds(0.8);
    assert!(game.health(friend) > before);
}

#[test]
fn the_bar_explains_its_spells_and_lets_clicks_through() {
    let mut game = start_playing();
    let me = game.player();
    let key = text_entity(&mut game, "Q");
    let slot = area(&game, key).center() + Vec2::new(12.0, 18.0);
    game.point(slot);
    let title = text_entity(&mut game, "Q   Affondo");
    assert!(game.get::<InheritedVisibility>(title).get());
    assert!(is_seen(&mut game, "95 danni"));
    game.click(slot, MouseButton::Right);
    game.seconds(0.5);
    assert!(game.get::<Position>(me).0.distance(START) > 0.3);
    game.point(Vec2::new(640.0, 300.0));
    assert!(!game.get::<InheritedVisibility>(title).get());
}

#[test]
fn who_falls_reads_why_even_after_waking_up() {
    let mut game = start_playing();
    let me = game.player();
    let masked = game.dummy(ActorKind::MaskedBlade, START + Vec2::X * 2.0);
    game.set(masked, Guise("Luna_92".to_owned()));
    game.steps(3);
    game.hit(masked, SpellId::Slash, &[me], 50.0);
    game.steps(2);
    assert!(!game.shows("Ti ha sconfitto"));
    game.hit(masked, SpellId::Slash, &[me], 100_000.0);
    game.steps(5);
    assert!(game.shows("Ti ha sconfitto"));
    assert!(game.shows("Luna_92: Fendente"));
    assert!(!game.shows(ActorKind::MaskedBlade.def().name));

    game.seconds(5.0);
    assert!(!game.has::<Dead>(me));
    assert!(game.shows("Ti ha sconfitto"));
    game.click_text("X");
    game.steps(2);
    assert!(!game.shows("Ti ha sconfitto"));
}

#[test]
fn the_selected_enemy_shows_what_it_casts() {
    let mut game = start_playing();
    let enemy = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.0);
    game.steps(3);
    game.resource_mut::<Selection>().0 = Some(enemy);
    let me = game.player();
    let name = SpellId::HeavyBlow.def().name;
    game.cast(enemy, SpellId::HeavyBlow, START, Some(me));
    game.steps(2);
    assert!(is_seen(&mut game, name));
    game.seconds(4.0);
    game.set(enemy, Guise("Luna_92".to_owned()));
    game.cast(enemy, SpellId::HeavyBlow, START, Some(me));
    game.steps(2);
    assert!(game.has::<Casting>(enemy));
    assert!(!is_seen(&mut game, name));
}

#[test]
fn the_inspected_enemy_has_its_window_until_it_falls() {
    let mut game = start_playing();
    let place = START + Vec2::X * 3.0;
    let enemy = game.dummy(ActorKind::Goblin, place);
    game.steps(3);
    let spot = game.on_screen(START + Vec2::Y * 5.0);
    game.point(spot);
    game.press(KeyCode::KeyY);
    assert!(game.shows("Seleziona chi vuoi ispezionare"));

    point_at(&mut game, place);
    game.press(KeyCode::KeyY);
    for text in ["Difesa fisica", "Attacco: ", "Fendente"] {
        assert!(game.shows(text), "{text}");
    }
    // Whole on the screen, however much there is to say.
    let line = text_entity(&mut game, "Spell");
    let window = window_around(&game, line);
    let screen = Rect::from_corners(Vec2::ZERO, SCREEN);
    assert!(
        screen.contains(window.min) && window.min.y > 120.0,
        "{window:?}"
    );

    // Escape closes only this.
    game.press(KeyCode::Escape);
    game.steps(2);
    assert!(!game.shows("Difesa fisica"));
    assert!(!game.resource::<SettingsWindow>().is_open);
    game.press(KeyCode::KeyY);
    assert!(game.shows("Difesa fisica"));
    game.press(KeyCode::KeyY);
    assert!(!game.shows("Difesa fisica"));
    game.press(KeyCode::KeyY);
    game.set_health(enemy, 0.0);
    game.steps(5);
    assert!(!game.shows("Difesa fisica"));
}

#[test]
fn a_fight_counts_its_seconds() {
    let mut game = start_playing();
    let me = game.player();
    game.set(me, InCombat::default());
    game.steps(3);
    assert!(is_seen(&mut game, "In combattimento: "));
}
