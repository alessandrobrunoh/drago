//! What makes the game more comfortable, without changing its rules.

use drago_client::{
    actors::player::PlayerCommand,
    combat::{cast::Casting, damage::Dead},
    config::KO_TIME,
    dungeons::{Slot as DungeonSlot, Stragglers, masquerade::Guise},
    items::{catalog::Rune, inventory::Worn},
    keys::{Action, Keys},
    selection::Tracked,
    ui::{inspect::InspectWindow, settings::Tab, waypoint::Waypoint},
};

use super::*;

const SCREEN: Vec2 = Vec2::new(1280.0, 720.0);

/// The biggest thing with a color around an entity, screens excluded.
pub fn window_around(game: &Game, inside: Entity) -> Rect {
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
        (Tab::Appearance, "Aspetto", "Tema dell'interfaccia"),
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
fn inventory_opens_private_stats_on_its_left() {
    let mut game = start_in_city(UVec2::new(1920, 1080));
    game.press(KeyCode::KeyI);
    game.steps(3);
    game.click_text("<");
    game.steps(3);
    let title = text_entity(&mut game, "0 Fama");
    assert!(area(&game, title).max.x < game.slot(Place::Bag(0)).x);
    game.press(KeyCode::Escape);
    assert!(game.resource::<InventoryWindow>().is_open);
}

#[test]
fn the_bag_has_eight_columns_on_every_screen() {
    for (size, columns) in [(UVec2::new(1280, 720), 8), (UVec2::new(1920, 1080), 8)] {
        let mut game = start_in_city(size);
        game.press(KeyCode::KeyI);
        game.steps(3);
        let first = game.slot(Place::Bag(0));
        let last = game.slot(Place::Bag(columns - 1));
        let next = game.slot(Place::Bag(columns));
        assert_eq!(first.y, last.y);
        assert_eq!(first.x, next.x);
        assert!(next.y > first.y);
    }
}

#[test]
fn theme_changes_without_closing_settings() {
    use drago_client::settings::Theme;
    let mut game = start_playing();
    game.press(KeyCode::Escape);
    click_word(&mut game, "Aspetto");
    for (name, theme) in [("Ferro", Theme::Iron), ("Cuoio", Theme::Leather)] {
        game.steps(3);
        click_word(&mut game, name);
        game.steps(3);
        assert_eq!(game.resource::<Settings>().theme, theme);
        assert_eq!(game.resource::<SettingsWindow>().tab, Tab::Appearance);
        assert!(game.shows("Tema dell'interfaccia"));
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

    // They do what they say. These arrows need no enemy.
    let player = game.player();
    take_bow(&mut game, player);
    game.press(KeyCode::KeyI);
    assert!(!game.resource::<InventoryWindow>().is_open);
    game.seconds(0.5);
    assert!(!game.get::<Cooldowns>(player).is_ready(SpellId::RunicFan));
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
    // Its spells take a moment, enough to read where they go. Without a rune
    // they are all for the enemies.
    let hand = Place::Equipped(Slot::Weapon);
    assert!(game.inventory(me).discard(hand, ItemId::RunicSabre));
    let rod = Item::new(ItemId::RunicRod);
    assert!(game.inventory(me).put(hand, rod));
    let selected = game.dummy(ActorKind::Goblin, START + Vec2::X * 2.0);
    let pointed = game.dummy(ActorKind::Goblin, START - Vec2::X * 2.0);
    game.steps(3);
    game.resource_mut::<Selection>().0 = Some(selected);
    let away = START + Vec2::Y * 5.0;

    let aim_of = |game: &mut Game, key: KeyCode| {
        game.set(me, Cooldowns::of_keys());
        game.press(key);
        game.steps(1);
        let aim = game.get::<Casting>(me).aim;
        game.seconds(1.0);
        aim
    };
    let spot = game.on_screen(away);
    game.point(spot);
    let orb = KeyCode::KeyQ;
    assert_eq!(aim_of(&mut game, orb).unit, Some(selected));
    // Whoever is right under the mouse comes first.
    point_at(&mut game, START - Vec2::X * 2.0);
    assert_eq!(aim_of(&mut game, orb).unit, Some(pointed));

    // Towards it, for a spell that only has a direction.
    let wall = KeyCode::KeyW;
    game.point(spot);
    assert!(aim_of(&mut game, wall).direction.dot(Vec2::X) > 0.99);
    game.resource_mut::<Settings>().aims_at_selected = false;
    assert!(aim_of(&mut game, wall).direction.dot(Vec2::Y) > 0.9);
    game.resource_mut::<Settings>().aims_at_selected = true;
    // Too far for the wall: the mouse again.
    game.place(selected, START + Vec2::X * 6.0);
    game.steps(3);
    assert!(aim_of(&mut game, wall).direction.dot(Vec2::Y) > 0.9);

    // Nobody dashes where they do not want to.
    game.place(selected, START + Vec2::X * 2.0);
    take_wooden_sword(&mut game, me);
    game.inventory(me).choose_spell(hand, SpellId::RunicDance);
    game.set(me, Cooldowns::of_keys());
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
    take_wooden_sword(&mut game, me);
    let friend = game.guest(7, START + Vec2::X * 2.0);
    game.set(me, Party(1));
    game.set(friend, Party(1));
    game.steps(3);
    game.resource_mut::<Selection>().0 = Some(friend);

    // The blow of the sword is only for enemies.
    game.key(KeyCode::AltLeft, ButtonState::Pressed);
    game.press(KeyCode::KeyQ);
    assert!(game.shows("Questa spell non si può usare su di te"));
    assert_eq!(game.resource::<Aiming>().0, None);
    game.key(KeyCode::AltLeft, ButtonState::Released);

    // The orb of the staff heals, with its Holy rune.
    game.wield(me, 1);
    for who in [me, friend] {
        // In a fight nobody gets better alone.
        game.set(who, InCombat::default());
        game.set_health(who, 500.0);
    }
    game.key(KeyCode::AltLeft, ButtonState::Pressed);
    game.press(KeyCode::KeyQ);
    game.key(KeyCode::AltLeft, ButtonState::Released);
    // At once, whatever the way of casting.
    assert_eq!(game.resource::<Aiming>().0, None);
    game.seconds(1.0);
    let healed = game.health(me);
    assert!(healed > 700.0, "{healed}");
    assert_eq!(game.health(friend), 500.0);

    // Without it, the companion who is selected. First the orb comes back.
    game.seconds(1.5);
    game.resource_mut::<Settings>().cast_mode = CastMode::Click;
    game.press(KeyCode::KeyQ);
    game.seconds(0.8);
    assert!(game.health(friend) > 700.0);
    assert_eq!(game.health(me), healed);
}

#[test]
fn the_bar_explains_its_spells_and_lets_clicks_through() {
    let mut game = start_playing();
    let me = game.player();
    take_wooden_sword(&mut game, me);
    let key = text_entity(&mut game, "Q");
    // The key is written under its slot.
    let slot = area(&game, key).center() - Vec2::Y * 35.0;
    game.point(slot);
    let title = text_entity(&mut game, "Q   Colpo netto");
    assert!(game.get::<InheritedVisibility>(title).get());
    assert!(game.shows("90 danni fisici"));
    game.click(slot, MouseButton::Right);
    game.seconds(0.5);
    assert!(game.get::<Position>(me).0.distance(START) > 0.3);
    game.point(Vec2::new(640.0, 300.0));
    assert!(!game.get::<InheritedVisibility>(title).get());
}

#[test]
fn who_falls_reads_why_until_they_get_up() {
    let mut game = start_playing();
    let me = game.player();
    let masked = game.dummy(ActorKind::MaskedBlade, START + Vec2::X * 2.0);
    game.set(masked, Guise("Luna_92".to_owned()));
    game.steps(3);
    game.hit(masked, SpellId::Slash, &[me], 50.0);
    game.steps(2);
    assert!(!game.shows("Sei a terra"));
    game.hit(masked, SpellId::Slash, &[me], 100_000.0);
    game.steps(5);
    // A monster only knocks out.
    assert!(game.shows("Sei a terra") && game.shows("Non perdi niente"));
    assert!(game.shows("Luna_92") && game.shows("Fendente"));
    assert!(!game.shows(ActorKind::MaskedBlade.def().name));

    game.click_text("Riduci");
    game.steps(2);
    assert!(game.shows("Sei a terra") && !game.shows("Non perdi niente"));

    game.seconds(f64::from(KO_TIME));
    assert!(!game.has::<Dead>(me));
    assert!(!game.shows("Sei a terra"));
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

/// The runic weapon, the rune and the spell with the longest words.
fn longest_spell() -> (ItemId, Rune, SpellId) {
    let runes = Rune::ALL;
    ItemId::ALL
        .into_iter()
        .filter(|id| id.is_runic())
        .flat_map(|id| {
            let spells = id.def().spells.iter().flat_map(|group| group.iter());
            spells.map(move |spell| (id, *spell))
        })
        .flat_map(|(id, spell)| runes.map(|rune| (id, rune, spell)))
        .max_by_key(|(_, rune, spell)| spell.runic_def(Some(*rune)).describe().chars().count())
        .unwrap()
}

#[test]
fn a_person_is_inspected_from_their_face() {
    let mut game = start_online();
    let friend = game.guest(7, START + Vec2::X * 2.0);
    let (weapon, rune, spell) = longest_spell();
    let mut item = Item::new(weapon);
    item.rune = Some(rune);
    item.choose(spell);
    let mut inventory = Inventory::empty();
    assert!(inventory.put(Place::Equipped(Slot::Weapon), item));
    // As the server sends it.
    game.set(friend, Worn::from(&inventory));
    game.resource_mut::<Selection>().0 = Some(friend);
    game.steps(4);

    let badge = text_entity(&mut game, "Ospite 7");
    let face = Vec2::new(
        area(&game, badge).min.x - 30.0,
        window_around(&game, badge).center().y,
    );
    game.click(face, MouseButton::Left);
    game.steps(3);
    let hint = "Clic su un oggetto: la sua scheda";
    assert_eq!(game.resource::<InspectWindow>().0, Some(friend));
    assert!(game.shows(hint), "the window is open");
    assert!(game.shows(weapon.def().name), "with the weapon");
    let def = spell.runic_def(Some(rune));
    assert!(!game.shows(def.name), "the spells are closed");

    // The button on the left opens the spells, and the game remembers it.
    game.click_text("<");
    game.steps(3);
    assert!(game.resource::<Settings>().inspects_spells);
    let line = text_entity(&mut game, def.name);
    let at = area(&game, line).center();
    game.point(at);
    game.steps(2);
    let screen = Rect::from_corners(Vec2::ZERO, SCREEN);
    let text = text_entity(&mut game, &def.describe());
    let window = window_around(&game, line);
    for (name, inside) in [("spells", window), ("words", area(&game, text))] {
        assert!(screen.contains(inside.min), "{name}: {inside:?}");
        assert!(screen.contains(inside.max), "{name}: {inside:?}");
    }
    let bottom = area(&game, text).max.y;
    let row = area(&game, line);
    let below = text_entity(&mut game, hint);
    let hint_area = area(&game, below);
    assert!(
        row.max.y < bottom && bottom <= hint_area.max.y,
        "{hint_area:?} {bottom}"
    );

    // A piece shows its card, without how worn it is.
    let world = game.app.world_mut();
    let name = world
        .query::<(&Text, &UiGlobalTransform)>()
        .iter(world)
        .filter(|(text, _)| text.0 == weapon.def().name)
        .map(|(_, at)| at.translation)
        // The one on the left is over the spells.
        .max_by(|a, b| a.x.total_cmp(&b.x))
        .unwrap();
    game.click(name - Vec2::Y * 60.0, MouseButton::Left);
    game.steps(3);
    assert!(game.shows("Attacco automatico") && !game.shows("Durabilità"));
    for name in ["Ospite 7", weapon.def().name] {
        let inside = text_entity(&mut game, name);
        let window = window_around(&game, inside);
        assert!(
            window.min.x >= 0.0 && window.max.x <= SCREEN.x,
            "{window:?}"
        );
    }

    game.press(KeyCode::Escape);
    game.steps(2);
    assert!(!game.shows(hint));
}

fn companion(name: &str, position: Vec2) -> Companion {
    Companion {
        name: name.to_owned(),
        health: 1.0,
        position,
    }
}

/// Online, in a party with who stands two tiles away and with Bruno, who is too
/// far to exist here.
fn start_in_party() -> (Game, Entity) {
    let mut game = start_online();
    let me = game.player();
    let friend = game.guest(7, START + Vec2::X * 2.0);
    game.set(me, Party(1));
    game.set(friend, Party(1));
    game.resource_mut::<Companions>().0 = vec![
        companion("Ospite 7", START + Vec2::X * 2.0),
        companion("Bruno", START + Vec2::X * 60.0),
    ];
    game.steps(3);
    (game, friend)
}

#[test]
fn a_name_of_the_party_chooses_and_lets_go() {
    let (mut game, friend) = start_in_party();
    let name = text_entity(&mut game, "Ospite 7");
    let at = area(&game, name).center();
    game.click(at, MouseButton::Left);
    assert_eq!(game.resource::<Selection>().0, Some(friend));
    game.click(at, MouseButton::Left);
    assert_eq!(game.resource::<Selection>().0, None);
    assert_eq!(game.resource::<Tracked>().name, None);

    // Moving the window from a name chooses nobody.
    game.drag(at, at + Vec2::new(200.0, 40.0));
    game.steps(2);
    assert_eq!(game.resource::<Tracked>().name, None);
    let moved = area(&game, name).center();
    assert!(moved.distance(at + Vec2::new(200.0, 40.0)) < 2.0);
    game.click(moved, MouseButton::Left);
    assert_eq!(game.resource::<Selection>().0, Some(friend));
}

#[test]
fn a_spell_on_a_name_is_for_that_companion() {
    let (mut game, friend) = start_in_party();
    let me = game.player();
    // On Q the orb of the staff: with its Holy rune it is for friends.
    game.wield(me, 1);
    let name = text_entity(&mut game, "Ospite 7");
    let near = area(&game, name).center();
    let name = text_entity(&mut game, "Bruno");
    let far = area(&game, name).center();

    /// Everything ordered to the server, which is not there.
    #[derive(Resource, Default)]
    struct Ordered(Vec<PlayerCommand>);
    game.app.init_resource::<Ordered>().add_systems(
        Update,
        |mut orders: MessageReader<FromClient<PlayerCommand>>, mut ordered: ResMut<Ordered>| {
            ordered.0.extend(orders.read().map(|order| order.message));
        },
    );
    // Whom the only spell ordered is for.
    let aims = |game: &mut Game| {
        let ordered = std::mem::take(&mut game.resource_mut::<Ordered>().0);
        let units: Vec<_> = ordered
            .iter()
            .filter_map(|order| match order {
                PlayerCommand::Cast { aim, .. } => Some(aim.unit),
                _ => None,
            })
            .collect();
        assert!(units.len() <= 1, "{units:?}");
        units.first().copied()
    };
    for mode in [CastMode::Click, CastMode::Release, CastMode::Confirm] {
        game.resource_mut::<Settings>().cast_mode = mode;
        game.point(near);
        game.press(KeyCode::KeyQ);
        if mode == CastMode::Confirm {
            game.click(near, MouseButton::Left);
        }
        assert_eq!(aims(&mut game), Some(Some(friend)), "{mode:?}");
        assert_eq!(game.resource::<Selection>().0, None);

        // Never on oneself, by mistake.
        game.point(far);
        game.press(KeyCode::KeyQ);
        if mode == CastMode::Confirm {
            game.click(far, MouseButton::Left);
        }
        assert!(game.shows("Compagno troppo lontano"), "{mode:?}");
        assert_eq!(aims(&mut game), None, "{mode:?}");
        game.press(KeyCode::KeyS);
    }
}

#[test]
fn companions_out_of_the_screen_have_a_name_on_its_border() {
    let (mut game, _) = start_in_party();
    let is_on_border = |game: &mut Game| {
        let world = game.app.world_mut();
        let visible = |name: &InheritedVisibility| name.get();
        world
            .query::<(&Text, &InheritedVisibility)>()
            .iter(world)
            .filter(|(text, seen)| text.starts_with("Bruno") && visible(seen))
            .count()
            > 1
    };
    assert!(!is_on_border(&mut game), "sixty tiles are too many");
    game.resource_mut::<Companions>().0[1].position = START + Vec2::X * 25.0;
    game.steps(3);
    assert!(is_on_border(&mut game));

    // The chosen one at any distance, with the tiles that are left.
    game.resource_mut::<Companions>().0[1].position = START + Vec2::X * 60.0;
    game.steps(3);
    assert!(!is_on_border(&mut game));
    // The name that was on the border is still written, but not seen.
    let world = game.app.world_mut();
    let (_, _, name) = world
        .query::<(&Text, &InheritedVisibility, &UiGlobalTransform)>()
        .iter(world)
        .find(|(text, seen, _)| text.0 == "Bruno" && seen.get())
        .expect("the name in the window of the party");
    let name = name.translation;
    game.click(name, MouseButton::Left);
    game.steps(3);
    assert!(is_on_border(&mut game) && is_seen(&mut game, "Bruno   60"));

    // In a dungeon there is no direction to go.
    let slot = DungeonSlot::all().next().unwrap();
    game.resource_mut::<Companions>().0[1].position = slot.first().corner().as_vec2() + 5.0;
    game.steps(3);
    assert!(!is_on_border(&mut game));
    assert!(is_seen(&mut game, "in un dungeon"));
}

/// Also in a crowd: the small map has a limited number of marks.
#[test]
fn the_last_enemies_of_a_floor_stay_on_the_small_map() {
    /// Only their mark is this wide.
    const SIDE: f32 = 9.0;
    let mut game = start_playing();
    let player = game.player();
    let floor = DungeonSlot::all().next().unwrap().first().layout();
    game.place(player, floor.arrival);
    for index in 0..60 {
        let side = Vec2::from_angle(index as f32) * 3.0;
        game.dummy(ActorKind::Goblin, floor.arrival + side);
    }
    let marks = |game: &mut Game| -> Vec<Entity> {
        let world = game.app.world_mut();
        world
            .query::<(Entity, &Node, &InheritedVisibility)>()
            .iter(world)
            .filter(|(_, node, seen)| node.width == px(SIDE) && seen.get())
            .map(|(entity, ..)| entity)
            .collect()
    };
    game.steps(3);
    assert!(marks(&mut game).is_empty());

    // Too far to be seen: it is on the border, whole.
    game.app
        .world_mut()
        .spawn(Stragglers(vec![floor.on.unwrap()]));
    game.steps(3);
    let found = marks(&mut game);
    assert_eq!(found.len(), 1);
    let world = game.app.world_mut();
    let mut maps = world.query_filtered::<Entity, With<Minimap>>();
    let map = maps.single(world).unwrap();
    let (map, mark) = (area(&game, map), area(&game, found[0]));
    assert!(map.contains(mark.min) && map.contains(mark.max));
}

#[test]
fn only_people_can_be_invited_and_not_twice() {
    let mut game = start_online();
    let other = game.guest(7, START + Vec2::X * 2.0);
    let enemy = game.dummy(ActorKind::Goblin, START - Vec2::X * 2.0);
    game.steps(3);
    assert!(!is_seen(&mut game, "Invita"));
    game.resource_mut::<Selection>().0 = Some(enemy);
    game.steps(3);
    let button = text_entity(&mut game, "Invita");
    assert_eq!(area(&game, button).width(), 0.0);
    game.resource_mut::<Selection>().0 = Some(other);
    game.steps(3);
    assert!(area(&game, button).width() > 0.0);
    game.click_text("Invita");
    let invite = SocialCommand::Invite {
        name: "Ospite 7".to_owned(),
    };
    assert_eq!(game.resource::<Asked>().0, [invite]);
    // The click is for the button, not for the world behind it.
    assert_eq!(game.resource::<Selection>().0, Some(other));

    let me = game.player();
    game.set(me, Party(1));
    game.resource_mut::<Companions>().0 = vec![companion("Ospite 7", START)];
    game.steps(3);
    assert_eq!(area(&game, button).width(), 0.0);
}

#[test]
fn a_wrong_order_is_not_said_to_everybody() {
    let mut game = start_online();
    game.press(KeyCode::Enter);
    game.write("/inivte Anna");
    game.press(KeyCode::Enter);
    game.steps(3);
    let text = "/inivte Anna".to_owned();
    assert_eq!(game.resource::<Asked>().0, [SocialCommand::Run { text }]);

    // The arrow brings it back, to correct it.
    game.press(KeyCode::Enter);
    game.press(KeyCode::ArrowUp);
    assert!(game.shows("Globale: /inivte Anna_"));
}

#[test]
fn what_is_gathered_is_told_and_the_bag_is_counted() {
    let mut game = start_playing();
    let me = game.player();
    let taken = |game: &mut Game| {
        let inventory = game.inventory(me);
        let bag = inventory.items();
        bag.filter(|(place, _)| matches!(place, Place::Bag(_)))
            .count()
    };
    let before = taken(&mut game);
    assert!(game.shows(&format!("Borsa {before}/64")));
    assert!(!game.shows("+1"), "what one starts with is no news");

    let wood = Item::new(ItemId::LightWood);
    assert!(game.inventory(me).add(wood));
    game.steps(3);
    assert!(is_seen(&mut game, "+1 Legno chiaro T1 (1)"));
    assert!(game.shows(&format!("Borsa {}/64", before + 1)));
    game.seconds(3.2);
    assert!(!game.shows("Legno chiaro"));
}

#[test]
fn a_tree_says_what_it_gives() {
    let mut game = start();
    let tree = plant(&mut game, 3, false);
    let mut map = game.resource_mut::<Map>();
    let tile = map.tile_mut(tree).expect("inside the map");
    tile.set_zone(Zone::Forest);
    game.click_text("Play");
    game.steps(5);
    let me = game.player();
    game.place(me, tile_center(tree) + Vec2::splat(2.0));
    game.seconds(0.6);
    let name = {
        let vein = game.resource::<Map>().vein(tree).expect("it is a tree");
        vein.material().def().name
    };

    let trunk = game.on_screen(tile_center(tree)) - Vec2::Y * 24.0;
    game.point(trunk);
    assert!(!is_written(&mut game, name), "not at once");
    game.seconds(0.5);
    assert!(is_written(&mut game, name));
    assert!(is_written(&mut game, "5/5"));
    assert!(is_written(
        &mut game,
        "Serve un'ascia di tier 1 o superiore"
    ));

    game.point(Vec2::new(5.0, 5.0));
    game.steps(2);
    assert!(!is_written(&mut game, name));
}

/// In the world, not on the interface.
fn is_written(game: &mut Game, text: &str) -> bool {
    let world = game.app.world_mut();
    let mut written = world.query::<&Text2d>();
    written.iter(world).any(|written| written.contains(text))
}

#[test]
fn the_waypoint_is_put_and_taken_away_on_the_map() {
    let mut game = start_playing();
    let me = game.player();
    let before = game.get::<Position>(me).0;
    let spot = Vec2::new(700.0, 300.0);
    game.press(KeyCode::KeyN);
    game.steps(3);
    game.click(spot, MouseButton::Right);
    let at = game.resource::<Waypoint>().0.expect("it was put");
    assert!(at.distance(before) > 5.0);
    game.click(spot, MouseButton::Right);
    assert_eq!(game.resource::<Waypoint>().0, None);

    // It stays with the map closed, until one arrives.
    game.click(spot, MouseButton::Right);
    game.press(KeyCode::KeyN);
    game.steps(3);
    assert_eq!(game.resource::<Waypoint>().0, Some(at));
    assert_eq!(game.get::<Position>(me).0, before, "nobody walks there");
    game.place(me, at + 2.0);
    game.steps(3);
    assert_eq!(game.resource::<Waypoint>().0, None);
}

#[test]
fn a_fight_counts_its_seconds() {
    let mut game = start_playing();
    let me = game.player();
    game.set(me, InCombat::default());
    game.steps(3);
    assert!(is_seen(&mut game, "In combattimento: 10"));
}
