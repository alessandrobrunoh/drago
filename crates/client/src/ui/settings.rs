//! Settings window, over the starting screen or over the game. The game waits,
//! but a world shared with others does not. Like the inventory it is built again
//! whenever something changes.

use bevy::{
    input::InputSystems,
    prelude::*,
    window::{MonitorSelection, PrimaryWindow, WindowMode},
};

use super::{
    EDGE, GOLD, INK, MUTED, RED, SLOT, TEXT, button,
    chat::is_not_writing,
    inventory::InventoryWindow,
    label,
    login::{self, LoginForm},
    panel,
    style::Surface,
    text_button,
};
use crate::{
    battle::Team,
    input::Aiming,
    items::{chest::AtChest, crafting::AtCrafter, sack::AtSack, vault::AtVault},
    keys::{Action, Keys, is_known},
    keys::{Action, Keys, is_known},
    net::Online,
    online::{LeaveGame, LocalPlayer},
    render::{DrawSet, atlas::Atlas},
    settings::{CastMode, LEVELS, Settings, Theme},
    state::AppState,
};

/// All the choices together are taller than the screen.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Game,
    Keys,
    Screen,
    Appearance,
}

impl Tab {
    const ALL: [Self; 4] = [Self::Game, Self::Keys, Self::Screen, Self::Appearance];

    fn name(self) -> &'static str {
        match self {
            Self::Game => "Gioco",
            Self::Keys => "Tasti",
            Self::Screen => "Audio e schermo",
            Self::Appearance => "Aspetto",
        }
    }
}

#[derive(Resource, Default, Debug)]
pub struct SettingsWindow {
    pub is_open: bool,
    /// The way back to the menu waits for a second click.
    pub is_leaving: bool,
    pub tab: Tab,
    /// The next key is for this action.
    pub waiting: Option<Action>,
    /// The last key pressed cannot be chosen.
    is_refused: bool,
}

#[derive(Component)]
struct Screen;

/// What leaving means, said before doing it.
#[derive(Clone, Copy)]
enum Farewell {
    Alone,
    Online,
    Battle,
}

impl Farewell {
    fn text(self) -> &'static str {
        match self {
            Self::Alone => "Da soli non si salva: ricomincerai da capo.",
            Self::Online => {
                "Il personaggio è salvato. In combattimento resta nel mondo per un po'."
            }
            Self::Battle => "Se non torni in tempo lasci la battaglia.",
        }
    }
}

/// What a control of the window changes.
#[derive(Clone, Copy)]
enum Change {
    Theme(Theme),
    Mode(CastMode),
    FirstClick(bool),
    Assistance,
    Selected,
    Numbers,
    Fullscreen,
    Background,
    Speed,
    Level(Level, u8),
    UsualKeys,
}

#[derive(Clone, Copy)]
enum Level {
    Effects,
    Music,
    Shake,
}

impl Level {
    fn of(self, settings: &mut Settings) -> &mut u8 {
        match self {
            Self::Effects => &mut settings.effects,
            Self::Music => &mut settings.music,
            Self::Shake => &mut settings.shake,
        }
    }
}

impl Change {
    fn apply(self, settings: &mut Settings) {
        match self {
            Self::Theme(theme) => settings.theme = theme,
            Self::Mode(mode) => settings.cast_mode = mode,
            Self::FirstClick(first) => settings.attacks_on_first_click = first,
            Self::Assistance => settings.assists_aim ^= true,
            Self::Selected => settings.aims_at_selected ^= true,
            Self::Numbers => settings.shows_numbers ^= true,
            Self::Fullscreen => settings.is_fullscreen ^= true,
            Self::Background => settings.mutes_in_background ^= true,
            Self::Speed => settings.shows_speed ^= true,
            Self::Level(level, value) => *level.of(settings) = value.min(LEVELS),
            Self::UsualKeys => settings.keys = Keys::default(),
        }
    }
}

pub struct SettingsWindowPlugin;

impl Plugin for SettingsWindowPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<SettingsWindow>()
            .add_systems(PreUpdate, take_key.after(InputSystems))
            .add_systems(
                Update,
                (
                    // Before the others close what they have open with the same key.
                    use_escape
                        .run_if(is_not_writing)
                        .before(DrawSet::Input)
                        .before(login::type_text),
                    (pause, rebuild).after(DrawSet::Input),
                    fill_screen,
                ),
                );
    }
}

/// The key pressed while an action waits for one. Nobody else sees it.
fn take_key(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut window: ResMut<SettingsWindow>,
    mut settings: ResMut<Settings>,
) {
    let Some(action) = window.waiting else {
        return;
    };
    if !window.is_open {
        window.waiting = None;
        return;
    }
    let Some(code) = keys.get_just_pressed().next().copied() else {
        return;
    };
    keys.clear();
    window.is_refused = false;
    if code == KeyCode::Escape {
        window.waiting = None;
    } else if is_known(code) {
        window.waiting = None;
        settings.keys.set(action, code);
    } else {
        window.is_refused = true;
    }
}

/// The key pressed while an action waits for one. Nobody else sees it.
fn take_key(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut window: ResMut<SettingsWindow>,
    mut settings: ResMut<Settings>,
) {
    let Some(action) = window.waiting else {
        return;
    };
    if !window.is_open {
        window.waiting = None;
        return;
    }
    let Some(code) = keys.get_just_pressed().next().copied() else {
        return;
    };
    keys.clear();
    window.is_refused = false;
    if code == KeyCode::Escape {
        window.waiting = None;
    } else if is_known(code) {
        window.waiting = None;
        settings.keys.set(action, code);
    } else {
        window.is_refused = true;
    }
}

type Visiting = Or<(With<AtChest>, With<AtVault>, With<AtSack>, With<AtSack>, With<AtCrafter>)>;

fn use_escape(
    keys: Res<ButtonInput<KeyCode>>,
    state: Res<State<AppState>>,
    aiming: Res<Aiming>,
    inventory: Res<InventoryWindow>,
    visiting: Query<(), (With<LocalPlayer>, Visiting)>,
    form: Res<LoginForm>,
    mut window: ResMut<SettingsWindow>,
) {
    if !keys.just_pressed(KeyCode::Escape) {
        return;
    }
    // What the same key closes or cancels first.
    let is_busy = match state.get() {
        AppState::Menu => form.is_open,
        AppState::Playing => aiming.0.is_some() || inventory.is_open || !visiting.is_empty(),
    };
    window.is_open = !window.is_open && !is_busy;
}

fn pause(
    window: Res<SettingsWindow>,
    online: Option<Res<Online>>,
    mut time: ResMut<Time<Virtual>>,
) {
    let stops = window.is_open && online.is_none();
    if stops != time.is_paused() {
        if stops {
            time.pause();
        } else {
            time.unpause();
        }
    }
}

fn fill_screen(settings: Res<Settings>, mut window: Single<&mut Window, With<PrimaryWindow>>) {
    if !settings.is_changed() {
        return;
    }
    let mode = if settings.is_fullscreen {
        WindowMode::BorderlessFullscreen(MonitorSelection::Current)
    } else {
        WindowMode::Windowed
    };
    if window.mode != mode {
        window.mode = mode;
    }
}

fn rebuild(
    mut commands: Commands,
    atlas: Res<Atlas>,
    settings: Res<Settings>,
    state: Res<State<AppState>>,
    online: Option<Res<Online>>,
    fighting: Query<(), (With<LocalPlayer>, With<Team>)>,
    mut window: ResMut<SettingsWindow>,
    drawn: Query<Entity, With<Screen>>,
) {
    // Who loses the connection finds the window still open on the menu.
    if !window.is_changed() && !settings.is_changed() && !state.is_changed() {
        return;
    }
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if !window.is_open {
        window.bypass_change_detection().is_leaving = false;
        return;
    }
    let is_leaving = window.is_leaving;
    let farewell = if online.is_none() {
        Farewell::Alone
    } else if fighting.is_empty() {
        Farewell::Online
    } else {
        Farewell::Battle
    };
    let is_playing = *state.get() == AppState::Playing;
    commands
        .spawn((
            Screen,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.7)),
            GlobalZIndex(20),
        ))
        .with_children(|screen| {
            screen
                .spawn(panel(Node {
                    width: px(690),
                    ..default()
                }))
                .with_children(|panel| {
                    spawn_header(panel, &atlas);
                    spawn_tabs(panel, &atlas, window.tab);
                    match window.tab {
                        Tab::Game => spawn_game(panel, &atlas, &settings),
                        Tab::Keys => spawn_keys(panel, &atlas, &settings.keys, &window),
                        Tab::Screen => spawn_screen(panel, &atlas, *settings),
                        Tab::Appearance => spawn_appearance(panel, &atlas, settings.theme),
                    }
                    if is_playing {
                        spawn_exit(panel, &atlas, is_leaving.then_some(farewell));
                    }
                });
        });
}

/// The way back to the menu, which asks first.
fn spawn_exit(panel: &mut ChildSpawnerCommands, atlas: &Atlas, asked: Option<Farewell>) {
    let node = Node {
        justify_content: JustifyContent::Center,
        min_height: px(38),
        ..line()
    };
    panel.spawn((node, Pickable::IGNORE)).with_children(|line| {
        let Some(farewell) = asked else {
            text_button(line, atlas, "Torna al menu", SLOT).observe(
                |_: On<PointerClick>, mut window: ResMut<SettingsWindow>| {
                    window.is_leaving = true;
                },
            );
            return;
        };
        line.spawn((
            Node {
                flex_grow: 1.0,
                flex_basis: px(0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_child(label(atlas, farewell.text(), 20.0, GOLD));
        text_button(line, atlas, "Sì, esci", RED).observe(
            |_: On<PointerClick>,
             mut window: ResMut<SettingsWindow>,
             mut leave: MessageWriter<LeaveGame>| {
                window.is_open = false;
                leave.write(LeaveGame);
            },
        );
        text_button(line, atlas, "Resta", SLOT).observe(
            |_: On<PointerClick>, mut window: ResMut<SettingsWindow>| {
                window.is_leaving = false;
            },
        );
    });
}

fn spawn_tabs(panel: &mut ChildSpawnerCommands, atlas: &Atlas, open: Tab) {
    panel
        .spawn((line(), Pickable::IGNORE))
        .with_children(|line| {
            for tab in Tab::ALL {
                let node = Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    height: px(38),
                    ..default()
                };
                control(line, atlas, tab.name(), tab == open, node).observe(
                    move |_: On<PointerClick>, mut window: ResMut<SettingsWindow>| {
                        window.tab = tab;
                        window.waiting = None;
                        window.is_refused = false;
                    },
                );
            }
        });
}

fn spawn_appearance(panel: &mut ChildSpawnerCommands, atlas: &Atlas, current: Theme) {
    title(panel, atlas, "Tema dell'interfaccia");
    panel
        .spawn((line(), Pickable::IGNORE))
        .with_children(|row| {
            for theme in Theme::ALL {
                let (name, description) = match theme {
                    Theme::Leather => ("Cuoio", "Pergamena chiara e borchie dorate"),
                    Theme::Iron => ("Ferro", "Fondo scuro e borchie di rame"),
                };
                row.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        flex_grow: 1.,
                        flex_basis: px(0),
                        row_gap: px(6),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|column| {
                    control(
                        column,
                        atlas,
                        name,
                        current == theme,
                        Node {
                            height: px(48),
                            ..default()
                        },
                    )
                    .observe(on_click(Change::Theme(theme)));
                    hint(column, atlas, description);
                });
            }
        });
    hint(
        panel,
        atlas,
        "La scelta si applica subito e resta salvata su questo dispositivo.",
    );
}

fn spawn_game(panel: &mut ChildSpawnerCommands, atlas: &Atlas, settings: &Settings) {
    title(panel, atlas, "Lancio delle spell");
    let mode = settings.cast_mode;
    panel
        .spawn((line(), Pickable::IGNORE))
        .with_children(|line| {
            for choice in CastMode::ALL {
                let node = Node {
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    height: px(42),
                    ..default()
                };
                control(line, atlas, choice.name(), choice == mode, node)
                    .observe(on_click(Change::Mode(choice)));
            }
        });
    hint(panel, atlas, mode.help());
    hint(
        panel,
        atlas,
        "Le spell su te stesso partono subito, in ogni modo.",
    );

    row(panel, atlas, "Attacca con:", |controls| {
        for (text, first) in [("1 clic", true), ("2 clic", false)] {
            let node = Node {
                width: px(84),
                height: px(36),
                ..default()
            };
            let is_chosen = settings.attacks_on_first_click == first;
            control(controls, atlas, text, is_chosen, node)
                .observe(on_click(Change::FirstClick(first)));
        }
    });
    switch(
        panel,
        atlas,
        "Mira assistita",
        settings.assists_aim,
        Change::Assistance,
    );
    hint(
        panel,
        atlas,
        "Le spell su un bersaglio scelgono il più vicino al mouse.",
    );
    switch(
        panel,
        atlas,
        "Mira al selezionato",
        settings.aims_at_selected,
        Change::Selected,
    );
    hint(
        panel,
        atlas,
        "Le spell vanno su chi hai selezionato, tranne scatti e salti.",
    );
    switch(
        panel,
        atlas,
        "Numeri dei danni",
        settings.shows_numbers,
        Change::Numbers,
    );
}

/// Every action with its key, and what never changes.
fn spawn_keys(
    panel: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    keys: &Keys,
    window: &SettingsWindow,
) {
    let (help, color) = match window.waiting {
        Some(_) if window.is_refused => ("Questo tasto non si può usare: provane un altro.", RED),
        Some(_) => ("Premi il nuovo tasto. Esc annulla.", GOLD),
        None => ("Clicca un tasto per cambiarlo.", MUTED),
    };
    panel.spawn(label(atlas, help, 20.0, color));
    let half = Action::ALL.len().div_ceil(2);
    let columns = Node {
        column_gap: px(24),
        ..default()
    };
    panel
        .spawn((columns, Pickable::IGNORE))
        .with_children(|columns| {
            for actions in Action::ALL.chunks(half) {
                let column = Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    ..default()
                };
                columns
                    .spawn((column, Pickable::IGNORE))
                    .with_children(|column| {
                        for action in actions {
                            spawn_key(column, atlas, *action, keys, window.waiting);
                        }
                    });
            }
        });
    for text in [
        "Clic destro: cammina, attacca, annulla la mira",
        "Clic sinistro: seleziona, raccoglie, usa, lancia la spell in mira",
        "Alt e il tasto di una spell: su te stesso     Rotella: avvicina",
        "Invio: chat, online     Esc: chiude le finestre, apre le impostazioni",
    ] {
        hint(panel, atlas, text);
    }
    let node = Node {
        width: px(130),
        height: px(34),
        ..default()
    };
    control(panel, atlas, "Ripristina", false, node).observe(on_click(Change::UsualKeys));
}

fn spawn_key(
    column: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    action: Action,
    keys: &Keys,
    waiting: Option<Action>,
) {
    let node = Node {
        justify_content: JustifyContent::SpaceBetween,
        height: px(36),
        ..line()
    };
    column.spawn((node, Pickable::IGNORE)).with_children(|row| {
        row.spawn(label(atlas, action.name(), 22.0, TEXT));
        let is_waiting = waiting == Some(action);
        let text = if is_waiting {
            "..."
        } else {
            keys.label(action)
        };
        let node = Node {
            width: px(84),
            height: px(32),
            ..default()
        };
        control(row, atlas, text, is_waiting, node).observe(
            move |_: On<PointerClick>, mut window: ResMut<SettingsWindow>| {
                window.waiting = Some(action);
                window.is_refused = false;
            },
        );
    });
}

fn spawn_screen(panel: &mut ChildSpawnerCommands, atlas: &Atlas, mut settings: Settings) {
    switch(
        panel,
        atlas,
        "Schermo intero",
        settings.is_fullscreen,
        Change::Fullscreen,
    );
    switch(
        panel,
        atlas,
        "Fotogrammi e ping",
        settings.shows_speed,
        Change::Speed,
    );
    hint(
        panel,
        atlas,
        "In alto a sinistra. Il ping solo quando giochi online.",
    );
    switch(
        panel,
        atlas,
        "Silenzio in secondo piano",
        settings.mutes_in_background,
        Change::Background,
    );
    hint(
        panel,
        atlas,
        "Niente musica ed effetti con un'altra finestra davanti.",
    );
    for (name, level) in [
        ("Scossa dello schermo", Level::Shake),
        ("Volume degli effetti", Level::Effects),
        ("Volume della musica", Level::Music),
    ] {
        let value = *level.of(&mut settings);
        slider(panel, atlas, name, level, value);
    }
}

fn line() -> Node {
    Node {
        column_gap: px(8),
        align_items: AlignItems::Center,
        ..default()
    }
}

fn spawn_header(panel: &mut ChildSpawnerCommands, atlas: &Atlas) {
    let node = Node {
        padding: UiRect::horizontal(px(10)),
        justify_content: JustifyContent::SpaceBetween,
        ..line()
    };
    panel
        .spawn((node, Surface::Ribbon, Pickable::IGNORE))
        .with_children(|line| {
            line.spawn(label(atlas, "Impostazioni", 40.0, GOLD));
            let mut close = line.spawn((
                Node {
                    width: px(34),
                    height: px(34),
                    border: px(2).all(),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::Center,
                    ..default()
                },
                BorderColor::all(EDGE),
            ));
            button(&mut close, SLOT);
            close.with_child(label(atlas, "X", 26.0, TEXT)).observe(
                |_: On<PointerClick>, mut window: ResMut<SettingsWindow>| {
                    window.is_open = false;
                },
            );
        });
}

fn title(panel: &mut ChildSpawnerCommands, atlas: &Atlas, text: &str) {
    panel.spawn(label(atlas, text, 26.0, TEXT));
}

fn hint(panel: &mut ChildSpawnerCommands, atlas: &Atlas, text: &str) {
    panel.spawn(label(atlas, text, 20.0, MUTED));
}

/// A button for a choice; the chosen one is lit.
fn control<'a>(
    parent: &'a mut ChildSpawnerCommands,
    atlas: &Atlas,
    text: &str,
    is_chosen: bool,
    node: Node,
) -> EntityCommands<'a> {
    let (back, edge, ink) = if is_chosen {
        (RED, GOLD, GOLD)
    } else {
        (SLOT, EDGE, TEXT)
    };
    let mut control = parent.spawn((
        Node {
            border: px(3).all(),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..node
        },
        BorderColor::all(edge),
        if is_chosen {
            Surface::Ribbon
        } else {
            Surface::Button
        },
    ));
    button(&mut control, back);
    control.with_child(label(atlas, text, 21.0, ink));
    control
}

fn on_click(change: Change) -> impl Fn(On<PointerClick>, ResMut<Settings>) + Send + Sync + 'static {
    move |_, mut settings| change.apply(&mut settings)
}

/// Name on the left, controls on the right.
fn row(
    panel: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    name: &str,
    controls: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let node = Node {
        justify_content: JustifyContent::SpaceBetween,
        height: px(38),
        ..line()
    };
    panel.spawn((node, Pickable::IGNORE)).with_children(|row| {
        row.spawn(label(atlas, name, 26.0, TEXT));
        row.spawn((line(), Pickable::IGNORE))
            .with_children(controls);
    });
}

fn switch(
    panel: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    name: &str,
    is_on: bool,
    change: Change,
) {
    row(panel, atlas, name, |controls| {
        let node = Node {
            width: px(84),
            height: px(36),
            ..default()
        };
        let text = if is_on { "Sì" } else { "No" };
        control(controls, atlas, text, is_on, node).observe(on_click(change));
    });
}

fn slider(panel: &mut ChildSpawnerCommands, atlas: &Atlas, name: &str, level: Level, value: u8) {
    let end = || Node {
        width: px(36),
        height: px(36),
        ..default()
    };
    row(panel, atlas, name, |controls| {
        let less = Change::Level(level, value.saturating_sub(1));
        control(controls, atlas, "-", false, end()).observe(on_click(less));
        controls
            .spawn((
                Node {
                    column_gap: px(3),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|steps| {
                for step in 1..=LEVELS {
                    let mut step_button = steps.spawn(Node {
                        width: px(15),
                        height: px(26),
                        ..default()
                    });
                    button(&mut step_button, if step <= value { GOLD } else { SLOT });
                    step_button.observe(on_click(Change::Level(level, step)));
                }
            });
        let more = Change::Level(level, value + 1);
        control(controls, atlas, "+", false, end()).observe(on_click(more));
    });
}
