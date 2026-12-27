//! Name and password to enter the shared world.

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

use super::{
    GOLD, INK, MUTED, SLOT, TEXT, button, label, panel,
    style::{Surface, heading},
};
use crate::{
    net::Online,
    online::{ConnectionProblem, Entrance, ServerAddress, Waiting, log_in},
    render::atlas::Atlas,
    settings::SettingsFile,
    state::AppState,
};

const LONGEST_NAME: usize = 16;
const LONGEST_PASSWORD: usize = 64;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Field {
    #[default]
    Name,
    Password,
}

#[derive(Resource, Debug, Default)]
pub struct LoginForm {
    pub is_open: bool,
    name: String,
    password: String,
    field: Field,
}

impl LoginForm {
    fn text(&mut self) -> (&mut String, usize) {
        match self.field {
            Field::Name => (&mut self.name, LONGEST_NAME),
            Field::Password => (&mut self.password, LONGEST_PASSWORD),
        }
    }

    fn change_field(&mut self) {
        self.field = match self.field {
            Field::Name => Field::Password,
            Field::Password => Field::Name,
        };
    }
}

#[derive(Component)]
struct LoginPanel;

pub struct LoginPlugin;

impl Plugin for LoginPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<LoginForm>()
            .add_systems(Startup, recall_name)
            .add_systems(OnEnter(AppState::Menu), explain_return)
            .add_systems(OnExit(AppState::Menu), close)
            .add_systems(
                Update,
                (type_text, rebuild)
                    .chain()
                    .run_if(in_state(AppState::Menu)),
            );
    }
}

/// A person sent back to the menu by a problem finds it written here.
fn explain_return(mut form: ResMut<LoginForm>, problem: Res<ConnectionProblem>) {
    form.is_open = problem.0.is_some();
}

/// Who played before has only the password to write.
fn recall_name(mut form: ResMut<LoginForm>, file: Option<Res<SettingsFile>>) {
    if let Some(name) = file.and_then(|file| file.load_name()) {
        form.name = name.chars().take(LONGEST_NAME).collect();
        form.field = Field::Password;
    }
}

/// The password does not stay in memory longer than needed. The name, which was
/// right, is kept for the next time.
fn close(
    mut form: ResMut<LoginForm>,
    online: Option<Res<Online>>,
    file: Option<Res<SettingsFile>>,
) {
    form.is_open = false;
    form.password.clear();
    if online.is_none() || form.name.is_empty() {
        return;
    }
    form.field = Field::Password;
    if let Some(file) = file
        && let Err(error) = file.save_name(&form.name)
    {
        warn!("The name could not be saved: {error}");
    }
}

/// Between the click and the entrance into the world.
fn is_busy(waiting: Option<Res<Waiting>>, online: Option<Res<Online>>) -> bool {
    waiting.is_some() || online.is_some()
}

pub(super) fn type_text(
    mut commands: Commands,
    mut keys: MessageReader<KeyboardInput>,
    held: Res<ButtonInput<KeyCode>>,
    mut form: ResMut<LoginForm>,
    server: Res<ServerAddress>,
    waiting: Option<Res<Waiting>>,
    online: Option<Res<Online>>,
) {
    if !form.is_open || is_busy(waiting, online) {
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
            Key::Tab => form.change_field(),
            Key::Escape => form.is_open = false,
            Key::Backspace => {
                form.text().0.pop();
            }
            Key::Enter => {
                send(&mut commands, &form, &server, Entrance::Login);
                return;
            }
            _ if is_shortcut => {}
            _ => {
                let typed = key.text.as_deref().unwrap_or_default();
                let (text, longest) = form.text();
                let room = longest.saturating_sub(text.chars().count());
                text.extend(typed.chars().filter(|it| !it.is_control()).take(room));
            }
        }
    }
}

fn send(commands: &mut Commands, form: &LoginForm, server: &ServerAddress, entrance: Entrance) {
    let (name, password) = (form.name.clone(), form.password.clone());
    log_in(commands, server, entrance, name, password);
}

fn rebuild(
    mut commands: Commands,
    atlas: Res<Atlas>,
    form: Res<LoginForm>,
    problem: Res<ConnectionProblem>,
    waiting: Option<Res<Waiting>>,
    online: Option<Res<Online>>,
    mut was_busy: Local<bool>,
    drawn: Query<Entity, With<LoginPanel>>,
) {
    let is_busy = is_busy(waiting, online);
    // The menu removes the panel by itself when it closes.
    let is_missing = form.is_open == drawn.is_empty();
    if !form.is_changed() && !problem.is_changed() && *was_busy == is_busy && !is_missing {
        return;
    }
    *was_busy = is_busy;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if !form.is_open {
        return;
    }
    let (notice, color) = match &problem.0 {
        _ if is_busy => ("Mi collego al server...", MUTED),
        Some(problem) => (problem.as_str(), Color::srgb_u8(255, 151, 141)),
        None => ("Tab: campo successivo     Invio: entra", MUTED),
    };
    commands
        .spawn((
            LoginPanel,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            // Also keeps the mouse away from the menu behind.
            BackgroundColor(INK.with_alpha(0.75)),
            GlobalZIndex(1),
            DespawnOnExit(AppState::Menu),
        ))
        .with_children(|screen| {
            screen
                .spawn(panel(Node {
                    width: px(560),
                    align_items: AlignItems::Center,
                    ..default()
                }))
                .with_children(|panel| {
                    panel.spawn(heading(&atlas, "Mondo condiviso"));
                    let hidden = "*".repeat(form.password.chars().count());
                    spawn_field(panel, &atlas, Field::Name, &form.name, form.field);
                    spawn_field(panel, &atlas, Field::Password, &hidden, form.field);
                    panel.spawn(label(&atlas, notice, 21.0, color));
                    if !is_busy {
                        spawn_buttons(panel, &atlas);
                    }
                });
        });
}

fn spawn_field(
    panel: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    field: Field,
    text: &str,
    active: Field,
) {
    let title = match field {
        Field::Name => "Nome",
        Field::Password => "Password",
    };
    let is_active = field == active;
    let cursor = if is_active { "_" } else { "" };
    panel
        .spawn((
            Node {
                width: percent(100),
                align_items: AlignItems::Center,
                column_gap: px(12),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn((
                Node {
                    width: px(96),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_child(label(
                atlas,
                title,
                21.0,
                if is_active { GOLD } else { TEXT },
            ));
            row.spawn((
                Node {
                    height: px(44),
                    flex_grow: 1.0,
                    flex_basis: px(0),
                    border: px(2).all(),
                    padding: px(14).horizontal(),
                    align_items: AlignItems::Center,
                    overflow: Overflow::clip(),
                    ..default()
                },
                Surface::Trim,
                BackgroundColor(if is_active { SLOT } else { INK }),
                BorderColor::all(if is_active { GOLD } else { INK }),
            ))
            .with_child(label(atlas, format!("{text}{cursor}"), 26.0, TEXT))
            .observe(move |_: On<PointerClick>, mut form: ResMut<LoginForm>| {
                form.field = field;
            });
        });
}

fn spawn_buttons(panel: &mut ChildSpawnerCommands, atlas: &Atlas) {
    let framed = |text: &'static str, surface: Surface, size: f32| {
        (
            Node {
                height: px(46),
                padding: px(22).horizontal(),
                align_items: AlignItems::Center,
                ..default()
            },
            surface,
            children![label(atlas, text, size, TEXT)],
        )
    };
    let enter = |entrance: Entrance| {
        move |_: On<PointerClick>,
              mut commands: Commands,
              form: Res<LoginForm>,
              server: Res<ServerAddress>| {
            send(&mut commands, &form, &server, entrance);
        }
    };
    panel
        .spawn((
            Node {
                column_gap: px(10),
                margin: px(6).top(),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            let mut login = row.spawn(framed("Entra", Surface::Trim, 26.0));
            button(&mut login, Color::srgb_u8(143, 32, 56));
            login.observe(enter(Entrance::Login));
            let mut register = row.spawn(framed("Crea personaggio", Surface::Button, 21.0));
            button(&mut register, SLOT);
            register.observe(enter(Entrance::Register));
            let mut back = row.spawn(framed("Indietro", Surface::Button, 21.0));
            button(&mut back, SLOT);
            back.observe(|_: On<PointerClick>, mut form: ResMut<LoginForm>| {
                form.is_open = false;
            });
        });
}
