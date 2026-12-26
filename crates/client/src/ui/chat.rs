//! Messages between people, in the bottom left corner. Only online.

use std::collections::VecDeque;

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

use super::{
    BUFF, EDGE, GOLD, GREEN, INK, MUTED, SLOT, TEXT, inventory, label, market::MarketWindow,
    settings::SettingsWindow,
};
use crate::{
    battle::Queued,
    config::LONGEST_MESSAGE,
    net::Online,
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    social::{Channel, ChatLine, SocialCommand, Voice},
    state::AppState,
};

/// Lines kept, and lines shown at most.
const KEPT: usize = 50;
const SHOWN: usize = 8;
/// Seconds a line stays on the screen while nobody is writing.
const FADE: f32 = 12.0;
const WIDTH: f32 = 410.0;

#[derive(Resource, Debug, Default)]
pub struct Chat {
    is_open: bool,
    channel: Channel,
    text: String,
    /// With the time of arrival.
    lines: VecDeque<(ChatLine, f32)>,
}

/// Condition of whatever else reads the keyboard. The market has fields to write
/// in too.
pub fn is_not_writing(chat: Res<Chat>, market: Res<MarketWindow>) -> bool {
    !chat.is_open && !market.is_writing()
}

#[derive(Component)]
struct ChatBox;

pub struct ChatPlugin;

impl Plugin for ChatPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Chat>()
            .add_systems(
                Update,
                (
                    // The key that closes the chat must not reach the others too.
                    write.after(DrawSet::Input).after(inventory::use_keys),
                    receive,
                    rebuild,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut chat: ResMut<Chat>) {
    *chat = Chat::default();
}

pub(super) fn write(
    mut keys: MessageReader<KeyboardInput>,
    held: Res<ButtonInput<KeyCode>>,
    online: Option<Res<Online>>,
    settings: Res<SettingsWindow>,
    market: Res<MarketWindow>,
    waiting: Query<(), (With<LocalPlayer>, With<Queued>)>,
    mut chat: ResMut<Chat>,
    mut commands: MessageWriter<SocialCommand>,
) {
    if market.is_writing() {
        keys.clear();
        return;
    }
    if online.is_none() || !waiting.is_empty() {
        keys.clear();
        // The room of the battles covers what one would be writing.
        if chat.is_open {
            chat.is_open = false;
        }
        return;
    }
    let is_shortcut = held.any_pressed([
        KeyCode::ControlLeft,
        KeyCode::ControlRight,
        KeyCode::SuperLeft,
        KeyCode::SuperRight,
    ]);
    for key in keys.read().filter(|key| key.state.is_pressed()) {
        if !chat.is_open {
            if key.logical_key == Key::Enter && !key.repeat && !settings.is_open {
                chat.is_open = true;
            }
            continue;
        }
        match key.logical_key {
            Key::Enter => {
                let text = std::mem::take(&mut chat.text);
                chat.is_open = false;
                if let Some(command) = understand(&text, chat.channel) {
                    commands.write(command);
                }
            }
            Key::Escape => {
                chat.is_open = false;
                chat.text.clear();
            }
            Key::Tab => {
                chat.channel = match chat.channel {
                    Channel::World => Channel::Party,
                    Channel::Party => Channel::World,
                };
            }
            Key::Backspace => {
                chat.text.pop();
            }
            _ if is_shortcut => {}
            _ => {
                let typed = key.text.as_deref().unwrap_or_default();
                let room = LONGEST_MESSAGE.saturating_sub(chat.text.chars().count());
                chat.text
                    .extend(typed.chars().filter(|it| !it.is_control()).take(room));
            }
        }
    }
}

/// What a line asks: some words are not to be said but done.
fn understand(text: &str, channel: Channel) -> Option<SocialCommand> {
    let text = text.trim();
    let (first, rest) = text.split_once(' ').unwrap_or((text, ""));
    match first {
        "" => None,
        "/invite" | "/invita" => Some(SocialCommand::Invite {
            name: rest.trim().to_owned(),
        }),
        "/leave" | "/esci" => Some(SocialCommand::LeaveParty),
        _ => Some(SocialCommand::Say {
            channel,
            text: text.to_owned(),
        }),
    }
}

fn receive(time: Res<Time>, mut news: MessageReader<ChatLine>, mut chat: ResMut<Chat>) {
    for line in news.read() {
        chat.lines.push_back((line.clone(), time.elapsed_secs()));
        if chat.lines.len() > KEPT {
            chat.lines.pop_front();
        }
    }
}

fn rebuild(
    mut commands: Commands,
    time: Res<Time>,
    atlas: Res<Atlas>,
    chat: Res<Chat>,
    drawn: Query<Entity, With<ChatBox>>,
    mut last_count: Local<usize>,
) {
    let now = time.elapsed_secs();
    let recent = chat
        .lines
        .iter()
        .rev()
        .take(SHOWN)
        .take_while(|(_, at)| chat.is_open || now - at < FADE)
        .count();
    if !chat.is_changed() && *last_count == recent {
        return;
    }
    *last_count = recent;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if recent == 0 && !chat.is_open {
        return;
    }
    commands
        .spawn((
            ChatBox,
            Node {
                position_type: PositionType::Absolute,
                left: px(14),
                bottom: px(16),
                width: px(WIDTH),
                padding: px(8).all(),
                flex_direction: FlexDirection::Column,
                row_gap: px(2),
                ..default()
            },
            BackgroundColor(INK.with_alpha(if chat.is_open { 0.85 } else { 0.55 })),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|chat_box| {
            for (line, _) in chat.lines.iter().skip(chat.lines.len() - recent) {
                let (text, color) = match &line.voice {
                    Voice::World(name) => (format!("{name}: {}", line.text), TEXT),
                    Voice::Party(name) => (format!("[Gruppo] {name}: {}", line.text), GREEN),
                    Voice::Game => (line.text.clone(), GOLD),
                };
                chat_box.spawn(label(&atlas, text, 20.0, color));
            }
            if chat.is_open {
                spawn_field(chat_box, &atlas, &chat);
            }
        });
}

fn spawn_field(chat_box: &mut ChildSpawnerCommands, atlas: &Atlas, chat: &Chat) {
    let (channel, color) = match chat.channel {
        Channel::World => ("Globale", BUFF),
        Channel::Party => ("Gruppo", GREEN),
    };
    chat_box
        .spawn((
            Node {
                border: px(2).all(),
                padding: UiRect::axes(px(8), px(4)),
                margin: px(4).top(),
                ..default()
            },
            BackgroundColor(SLOT),
            BorderColor::all(EDGE),
            Pickable::IGNORE,
        ))
        .with_child(label(
            atlas,
            format!("{channel}: {}_", chat.text),
            20.0,
            color,
        ));
    chat_box.spawn(label(
        atlas,
        "Tab: canale    Invio: manda    /invite Nome",
        17.0,
        MUTED,
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_words_are_orders() {
        let world = |text| understand(text, Channel::World);
        assert_eq!(world("   "), None);
        for text in ["/invite Anna", "/invita  Anna "] {
            let invite = SocialCommand::Invite {
                name: "Anna".to_owned(),
            };
            assert_eq!(world(text), Some(invite));
        }
        for text in ["/leave", "/esci"] {
            assert_eq!(world(text), Some(SocialCommand::LeaveParty));
        }
        assert_eq!(
            understand(" ciao a tutti ", Channel::Party),
            Some(SocialCommand::Say {
                channel: Channel::Party,
                text: "ciao a tutti".to_owned()
            })
        );
    }
}
