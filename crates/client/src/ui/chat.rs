//! Messages between people, in the bottom left corner. Who plays alone writes
//! only commands there.

use std::collections::VecDeque;

use bevy::{
    input::keyboard::{Key, KeyboardInput},
    prelude::*,
};

use super::{
    BUFF, GOLD, GREEN, INK, MUTED, SLOT, TAB_COLORS, TEXT,
    guild::GuildWindow,
    inventory::{self, Splitting, VaultWindow},
    label,
    market::MarketWindow,
    settings::SettingsWindow,
};
use crate::{
    battle::Queued,
    config::LONGEST_MESSAGE,
    guilds::GuildTag,
    net::Online,
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    social::{Channel, ChatLine, SocialCommand, Voice},
    state::AppState,
};

/// Of what is said in the guild.
const GUILD: Color = TAB_COLORS[7];
/// Lines kept, and lines shown at most.
const KEPT: usize = 50;
const SHOWN: usize = 8;
/// Seconds a line stays on the screen while nobody is writing.
const FADE: f32 = 12.0;
const WIDTH: f32 = 410.0;
/// Own lines that the arrows bring back.
const REMEMBERED: usize = 20;

#[derive(Resource, Debug, Default)]
pub struct Chat {
    is_open: bool,
    channel: Channel,
    text: String,
    /// With the time of arrival.
    lines: VecDeque<(ChatLine, f32)>,
    past: Past,
}

impl Chat {
    /// Whether something is being written: then Esc is for the chat.
    pub(super) fn is_open(&self) -> bool {
        self.is_open
    }

    fn hear(&mut self, line: ChatLine, now: f32) {
        self.lines.push_back((line, now));
        if self.lines.len() > KEPT {
            self.lines.pop_front();
        }
    }
}

/// What this person wrote since the game started, from the oldest.
#[derive(Debug, Default)]
struct Past {
    lines: VecDeque<String>,
    /// How many lines back the one on the screen is.
    back: usize,
}

impl Past {
    fn add(&mut self, text: &str) {
        self.back = 0;
        if text.trim().is_empty() || self.lines.back().is_some_and(|last| last == text) {
            return;
        }
        self.lines.push_back(text.to_owned());
        if self.lines.len() > REMEMBERED {
            self.lines.pop_front();
        }
    }

    /// The line before the one on the screen. The oldest one stays there.
    fn older(&mut self) -> Option<String> {
        self.back = (self.back + 1).min(self.lines.len());
        self.current()
    }

    /// The line after; an empty one after the last.
    fn newer(&mut self) -> String {
        self.back = self.back.saturating_sub(1);
        self.current().unwrap_or_default()
    }

    fn current(&self) -> Option<String> {
        let index = self.lines.len().checked_sub(self.back)?;
        self.lines.get(index).cloned()
    }
}

/// Condition of whatever else reads the keyboard. The market has fields to write
/// in too, and so have the dialog of a tab of the vault and the window of the
/// guild.
pub(crate) fn is_not_writing(
    chat: Res<Chat>,
    market: Res<MarketWindow>,
    vault: Res<VaultWindow>,
    guild: Res<GuildWindow>,
    friends: Res<super::friends::Open>,
    splitting: Res<Splitting>,
) -> bool {
    !chat.is_open
        && !market.is_writing()
        && !vault.is_writing()
        && !guild.is_writing()
        && !friends.is_writing()
        && splitting.0.is_none()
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
    time: Res<Time>,
    mut keys: MessageReader<KeyboardInput>,
    held: Res<ButtonInput<KeyCode>>,
    online: Option<Res<Online>>,
    settings: Res<SettingsWindow>,
    (market, vault, guild): (Res<MarketWindow>, Res<VaultWindow>, Res<GuildWindow>),
    (friends, splitting): (Res<super::friends::Open>, Res<Splitting>),
    waiting: Query<(), (With<LocalPlayer>, With<Queued>)>,
    in_guild: Query<(), (With<LocalPlayer>, With<GuildTag>)>,
    mut chat: ResMut<Chat>,
    mut commands: MessageWriter<SocialCommand>,
) {
    // The dialog that splits a pile takes digits and Enter.
    if market.is_writing()
        || vault.is_writing()
        || guild.is_writing()
        || friends.is_writing()
        || splitting.0.is_some()
    {
        keys.clear();
        return;
    }
    let is_alone = online.is_none();
    if !waiting.is_empty() {
        keys.clear();
        // The room of the battles covers what one would be writing.
        if chat.is_open {
            chat.is_open = false;
        }
        return;
    }
    // Out of the guild, its channel is not there any more.
    if chat.channel == Channel::Guild && in_guild.is_empty() {
        chat.channel = Channel::World;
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
                chat.past.add(&text);
                match understand(&text, chat.channel) {
                    Some(SocialCommand::Say { .. }) if is_alone => {
                        let line = ChatLine {
                            voice: Voice::Game,
                            text: "Da soli non ti legge nessuno. Con /aiuto leggi i comandi"
                                .to_owned(),
                        };
                        chat.hear(line, time.elapsed_secs());
                    }
                    Some(command) => {
                        commands.write(command);
                    }
                    None => {}
                }
            }
            Key::Escape => {
                chat.is_open = false;
                chat.text.clear();
                chat.past.back = 0;
            }
            Key::ArrowUp => {
                if let Some(text) = chat.past.older() {
                    chat.text = text;
                }
            }
            Key::ArrowDown => {
                let text = chat.past.newer();
                chat.text = text;
            }
            Key::Tab if is_alone => {}
            Key::Tab => {
                chat.channel = match chat.channel {
                    Channel::World => Channel::Party,
                    Channel::Party if !in_guild.is_empty() => Channel::Guild,
                    Channel::Party | Channel::Guild => Channel::World,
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

/// What a line asks: those that start with `/` are not to be said but done. The
/// rules know the commands, and answer to who writes a wrong one.
fn understand(text: &str, channel: Channel) -> Option<SocialCommand> {
    let text = text.trim().to_owned();
    if text.is_empty() {
        return None;
    }
    Some(if text.starts_with('/') {
        SocialCommand::Run { text }
    } else {
        SocialCommand::Say { channel, text }
    })
}

fn receive(time: Res<Time>, mut news: MessageReader<ChatLine>, mut chat: ResMut<Chat>) {
    for line in news.read() {
        chat.hear(line.clone(), time.elapsed_secs());
    }
}

fn rebuild(
    mut commands: Commands,
    time: Res<Time>,
    atlas: Res<Atlas>,
    chat: Res<Chat>,
    online: Option<Res<Online>>,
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
            BackgroundColor(INK.with_alpha(if chat.is_open { 0.94 } else { 0.78 })),
            super::style::Surface::Trim,
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|chat_box| {
            for (line, _) in chat.lines.iter().skip(chat.lines.len() - recent) {
                let (text, color) = match &line.voice {
                    Voice::World(name) => (format!("{name}: {}", line.text), TEXT),
                    Voice::Party(name) => (
                        format!("[Gruppo] {name}: {}", line.text),
                        GREEN.lighter(0.15),
                    ),
                    Voice::Guild(name) => (format!("[Gilda] {name}: {}", line.text), GUILD),
                    Voice::Game => (line.text.clone(), GOLD),
                };
                chat_box.spawn(label(&atlas, text, 20.0, color));
            }
            if chat.is_open {
                spawn_field(chat_box, &atlas, &chat, online.is_none());
            }
        });
}

fn spawn_field(chat_box: &mut ChildSpawnerCommands, atlas: &Atlas, chat: &Chat, is_alone: bool) {
    let (channel, color) = match chat.channel {
        _ if is_alone => ("Comando", GOLD),
        Channel::World => ("Globale", BUFF),
        Channel::Party => ("Gruppo", GREEN.lighter(0.15)),
        Channel::Guild => ("Gilda", GUILD),
    };
    let help = if is_alone {
        "Invio: manda    /aiuto: i comandi"
    } else {
        "Tab: canale    Invio: manda    /aiuto: i comandi"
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
            BorderColor::all(color),
            Pickable::IGNORE,
        ))
        .with_child(label(
            atlas,
            format!("{channel}: {}_", chat.text),
            21.0,
            color,
        ));
    chat_box.spawn(label(atlas, help, 18.0, MUTED));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn some_words_are_orders() {
        assert_eq!(understand("   ", Channel::World), None);
        for text in ["/invite Anna", "/inivte Anna"] {
            let line = format!(" {text} ");
            let text = text.to_owned();
            let command = understand(&line, Channel::World);
            assert_eq!(command, Some(SocialCommand::Run { text }));
        }
        assert_eq!(
            understand(" ciao a tutti ", Channel::Party),
            Some(SocialCommand::Say {
                channel: Channel::Party,
                text: "ciao a tutti".to_owned()
            })
        );
    }

    #[test]
    fn the_arrows_bring_back_what_was_written() {
        let mut past = Past::default();
        assert_eq!(past.older(), None);
        assert_eq!(past.newer(), "");
        for text in ["uno", "due", "due", "  ", "tre"] {
            past.add(text);
        }
        for text in ["tre", "due", "uno", "uno"] {
            assert_eq!(past.older().as_deref(), Some(text));
        }
        for text in ["due", "tre", "", ""] {
            assert_eq!(past.newer(), text);
        }
        for number in 0..REMEMBERED + 5 {
            past.add(&number.to_string());
        }
        assert_eq!(past.lines.len(), REMEMBERED);
        assert_eq!(past.lines.front().map(String::as_str), Some("5"));
    }
}
