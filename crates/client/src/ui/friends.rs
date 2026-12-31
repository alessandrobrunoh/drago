//! Online requests and the persistent list of friends.

use bevy::{
    input::{
        InputSystems,
        keyboard::{Key, KeyboardInput},
    },
    prelude::*,
};

use crate::{
    net::Online,
    render::atlas::Atlas,
    social::{FriendList, FriendState, SocialCommand},
    state::AppState,
};

use super::{
    GOLD, GREEN, MUTED, SLOT, TEXT, chat::is_not_writing, label, panel, scroll, text_button,
};

pub(super) struct FriendsPlugin;

#[derive(Resource, Default)]
pub(crate) struct Open(pub(super) bool, bool, Option<String>);

impl Open {
    pub(super) fn is_writing(&self) -> bool {
        self.0 && self.2.is_some()
    }

    pub(super) fn close(&mut self) {
        self.0 = false;
        self.2 = None;
    }
}

#[derive(Component)]
struct FriendsPanel;

impl Plugin for FriendsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Open>()
            .add_systems(
                PreUpdate,
                toggle
                    .after(InputSystems)
                    .run_if(is_not_writing)
                    .run_if(in_state(AppState::Playing))
                    .run_if(resource_exists::<Online>),
            )
            .add_systems(
                Update,
                (write_name.after(super::chat::write), draw)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                OnExit(AppState::Playing),
                |mut open: ResMut<Open>, mut friends: ResMut<FriendList>| {
                    *open = Open::default();
                    friends.0.clear();
                },
            );
    }
}

fn toggle(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut open: ResMut<Open>,
    mut guild: ResMut<super::guild::GuildWindow>,
) {
    if keys.clear_just_pressed(KeyCode::KeyO) {
        open.0 = !open.0;
        if open.0 {
            guild.is_open = false;
            guild.field = None;
        }
    } else if open.0 && keys.clear_just_pressed(KeyCode::Escape) {
        open.0 = false;
    }
}

fn write_name(
    mut keys: MessageReader<KeyboardInput>,
    mut open: ResMut<Open>,
    mut orders: MessageWriter<SocialCommand>,
) {
    if !open.is_writing() {
        keys.clear();
        return;
    }
    for key in keys.read().filter(|key| key.state.is_pressed()) {
        match key.logical_key {
            Key::Escape => {
                open.2 = None;
                break;
            }
            Key::Enter => {
                send_request(&mut open, &mut orders);
                break;
            }
            Key::Backspace => {
                open.2.as_mut().unwrap().pop();
            }
            _ => {
                let name = open.2.as_mut().unwrap();
                let left = 24usize.saturating_sub(name.chars().count());
                name.extend(
                    key.text
                        .as_deref()
                        .unwrap_or("")
                        .chars()
                        .filter(|c| !c.is_control())
                        .take(left),
                );
            }
        }
    }
}

fn send_request(open: &mut Open, orders: &mut MessageWriter<SocialCommand>) {
    if let Some(name) = open
        .2
        .as_deref()
        .map(str::trim)
        .filter(|name| !name.is_empty())
    {
        orders.write(SocialCommand::FriendRequest {
            name: name.to_owned(),
        });
        open.2 = None;
        open.1 = true;
    }
}

fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    open: Res<Open>,
    online: Option<Res<Online>>,
    friends: Res<FriendList>,
    drawn: Query<(Entity, &Children), With<FriendsPanel>>,
    positions: Query<&ScrollPosition>,
) {
    let visible = open.0 && online.is_some();
    if visible && !drawn.is_empty() && !open.is_changed() && !friends.is_changed() {
        return;
    }
    let mut position = ScrollPosition::default();
    for (entity, children) in &drawn {
        if let Some(old) = children
            .into_iter()
            .find_map(|&child| positions.get(child).ok())
        {
            position = old.clone();
        }
        commands.entity(entity).despawn();
    }
    if !visible {
        return;
    }
    commands
        .spawn((
            FriendsPanel,
            panel(super::left_sidebar()),
            GlobalZIndex(2),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|window| {
            window
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                })
                .with_children(|head| {
                    head.spawn(label(&atlas, "Amici", 28.0, GOLD));
                    text_button(head, &atlas, "X", SLOT)
                        .observe(|_: On<PointerClick>, mut open: ResMut<Open>| open.close());
                });
            window
                .spawn(Node {
                    column_gap: px(8),
                    ..default()
                })
                .with_children(|tabs| {
                    for (requests, title) in [(false, "Amici"), (true, "Richieste")] {
                        text_button(tabs, &atlas, title, SLOT).observe(
                            move |_: On<PointerClick>, mut open: ResMut<Open>| open.1 = requests,
                        );
                    }
                });
            window
                .spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        row_gap: px(8),
                        min_height: px(0),
                        flex_grow: 1.0,
                        overflow: Overflow::scroll_y(),
                        ..default()
                    },
                    position,
                ))
                .observe(scroll)
                .with_children(|list| {
                    for entry in friends
                        .0
                        .iter()
                        .filter(|entry| (entry.state != FriendState::Accepted) == open.1)
                    {
                        list.spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: px(6),
                            flex_shrink: 0.0,
                            ..default()
                        })
                        .with_children(|row| {
                            let (status, color) = match entry.state {
                                FriendState::Incoming => ("Richiesta ricevuta", GOLD),
                                FriendState::Outgoing => ("Richiesta inviata", MUTED),
                                FriendState::Accepted if entry.online => ("In linea", GREEN),
                                FriendState::Accepted => ("Non in linea", MUTED),
                            };
                            row.spawn(Node {
                                flex_direction: FlexDirection::Column,
                                flex_grow: 1.0,
                                ..default()
                            })
                            .with_children(|name| {
                                name.spawn(label(&atlas, &entry.name, 23.0, TEXT));
                                name.spawn(label(&atlas, status, 18.0, color));
                            });
                            let other = entry.id;
                            if entry.state == FriendState::Incoming {
                                text_button(row, &atlas, "Accetta", SLOT)
                                    .observe(reply(other, true));
                            }
                            let cancel = match entry.state {
                                FriendState::Incoming => "Rifiuta",
                                FriendState::Outgoing => "Annulla",
                                FriendState::Accepted => "Rimuovi",
                            };
                            text_button(row, &atlas, cancel, SLOT).observe(reply(other, false));
                        });
                    }
                });
            window.spawn(Node::default()).with_children(|buttons| {
                text_button(buttons, &atlas, "Aggiungi amico", SLOT).observe(
                    |_: On<PointerClick>, mut open: ResMut<Open>| open.2 = Some(String::new()),
                );
            });
        });
    if let Some(name) = &open.2 {
        super::dialog(&mut commands, FriendsPanel, |window| {
            window.spawn(super::style::heading(&atlas, "Aggiungi amico"));
            super::look_picker::field(window, &atlas, name, "Nome del personaggio", true);
            window
                .spawn(Node {
                    column_gap: px(8),
                    ..default()
                })
                .with_children(|buttons| {
                    text_button(buttons, &atlas, "Invia richiesta", SLOT).observe(
                        |_: On<PointerClick>,
                         mut open: ResMut<Open>,
                         mut out: MessageWriter<SocialCommand>| {
                            send_request(&mut open, &mut out)
                        },
                    );
                    text_button(buttons, &atlas, "Annulla", SLOT)
                        .observe(|_: On<PointerClick>, mut open: ResMut<Open>| open.2 = None);
                });
        });
    }
}

fn reply(other: u64, accept: bool) -> impl Fn(On<PointerClick>, MessageWriter<SocialCommand>) {
    move |click, mut orders| {
        if click.button == PointerButton::Primary {
            orders.write(SocialCommand::FriendReply { other, accept });
        }
    }
}
