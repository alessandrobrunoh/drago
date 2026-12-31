use bevy::prelude::*;
use drago_rules::mail::{MailRequest, Mailbox};

use super::{GOLD, MUTED, SLOT, TEXT, label, panel, scroll, text_button};
use crate::{net::Online, render::atlas::Atlas, state::AppState};

pub(super) struct MailPlugin;

#[derive(Resource, Default)]
struct Window {
    open: bool,
    letter: Option<i64>,
}

pub(super) fn entry(row: &mut ChildSpawnerCommands, atlas: &Atlas) {
    let mut button = row.spawn(super::button_frame(SLOT));
    super::button(&mut button, SLOT);
    button
        .with_child(label(atlas, "Posta", 26.0, TEXT))
        .observe(
            |_: On<PointerClick>, mut win: ResMut<Window>, mut out: MessageWriter<MailRequest>| {
                win.open = !win.open;
                win.letter = None;
                if win.open {
                    out.write(MailRequest::List);
                }
            },
        );
}

#[derive(Component)]
struct Inbox;

impl Plugin for MailPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Window>()
            .init_resource::<Mailbox>()
            .add_systems(
                Update,
                (receive, draw).chain().run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                OnExit(AppState::Playing),
                |mut win: ResMut<Window>, mut mail: ResMut<Mailbox>| {
                    *win = Window::default();
                    mail.0.clear();
                },
            );
    }
}

fn receive(mut inbox: MessageReader<Mailbox>, mut mailbox: ResMut<Mailbox>) {
    if let Some(mail) = inbox.read().last() {
        *mailbox = mail.clone();
    }
}

fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    online: Option<Res<Online>>,
    window: Res<Window>,
    mailbox: Res<Mailbox>,
    inbox: Query<Entity, With<Inbox>>,
) {
    if online.is_none() {
        return;
    }
    if window.open && !inbox.is_empty() && !window.is_changed() && !mailbox.is_changed() {
        return;
    }
    for entity in &inbox {
        commands.entity(entity).despawn();
    }
    if !window.open {
        return;
    }
    commands.spawn((
        Inbox,
        Node {
            position_type: PositionType::Absolute,
            width: percent(100),
            height: percent(100),
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            ..default()
        },
        Pickable::IGNORE,
        GlobalZIndex(6),
        DespawnOnExit(AppState::Playing),
    )).with_children(|root| {
        root.spawn(panel(Node { width: px(520), max_width: percent(95), height: px(450), max_height: percent(90), ..default() }))
            .with_children(|panel| {
                panel.spawn(label(&atlas, "Posta", 30.0, GOLD));
                panel.spawn((
                    Node { flex_direction: FlexDirection::Column, flex_grow: 1.0, min_height: px(0), row_gap: px(6), overflow: Overflow::scroll_y(), ..default() },
                    ScrollPosition::default(),
                )).observe(scroll).with_children(|list| {
                    if let Some(letter) = mailbox.0.iter().find(|letter| Some(letter.id) == window.letter) {
                        list.spawn(label(&atlas, &letter.title, 24.0, GOLD));
                        list.spawn(label(&atlas, &letter.body, 22.0, TEXT));
                        text_button(list, &atlas, "Torna alla lista", SLOT)
                            .observe(|_: On<PointerClick>, mut win: ResMut<Window>| win.letter = None);
                    } else {
                        if mailbox.0.is_empty() {
                            list.spawn(label(&atlas, "Nessuna notifica", 22.0, MUTED));
                        }
                        for letter in &mailbox.0 {
                            let id = letter.id;
                            let title = if letter.unread { format!("Nuova · {}", letter.title) } else { letter.title.clone() };
                            text_button(list, &atlas, &title, SLOT).observe(
                                move |_: On<PointerClick>, mut win: ResMut<Window>, mut out: MessageWriter<MailRequest>| {
                                    win.letter = Some(id);
                                    out.write(MailRequest::Read(id));
                                },
                            );
                        }
                    }
                });
                text_button(panel, &atlas, "Chiudi", SLOT)
                    .observe(|_: On<PointerClick>, mut win: ResMut<Window>| win.open = false);
            });
    });
}
