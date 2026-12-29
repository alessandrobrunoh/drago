//! The box of an invitation, for who does not have the window open: that shows
//! it itself.

use bevy::prelude::*;

use super::{Act, GuildWindow, on_click, parts};
use crate::{
    guilds::{GuildInvitation, OwnGuild},
    render::atlas::Atlas,
    state::AppState,
    ui::{MUTED, SLOT, TEXT, label, look_picker, panel, set_text, text_button},
};

#[derive(Component)]
pub(super) struct Popup;

/// The seconds left to answer.
#[derive(Component)]
pub(super) struct InvitationLeft;

pub(super) fn show(
    mut commands: Commands,
    atlas: Res<Atlas>,
    own: Res<OwnGuild>,
    window: Res<GuildWindow>,
    drawn: Query<Entity, With<Popup>>,
    mut last: Local<Option<(String, String)>>,
) {
    let invitation = own.invitation.as_ref().filter(|_| !window.is_open);
    let key = invitation.map(|it| (it.by.clone(), it.guild.clone()));
    if *last == key && key.is_some() == !drawn.is_empty() {
        return;
    }
    *last = key;
    for entity in &drawn {
        commands.entity(entity).try_despawn();
    }
    if let Some(invitation) = invitation {
        spawn(&mut commands, &atlas, invitation);
    }
}

fn spawn(commands: &mut Commands, atlas: &Atlas, invitation: &GuildInvitation) {
    commands
        .spawn((
            Popup,
            Node {
                position_type: PositionType::Absolute,
                // Under the one of the party, if both are there.
                top: px(290),
                width: percent(100),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(5),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|row| {
            row.spawn(panel(Node {
                align_items: AlignItems::Center,
                ..default()
            }))
            .with_children(|panel| {
                let text = format!("{} ti invita nella gilda", invitation.by);
                panel.spawn(label(atlas, text, 26.0, TEXT));
                panel
                    .spawn((parts::row(10.0), Pickable::IGNORE))
                    .with_children(|name| {
                        let (emblem, color) = (invitation.emblem, invitation.color);
                        look_picker::tile(name, atlas, emblem, color, 42.0, 36.0);
                        let color = super::word_color(color);
                        name.spawn(label(atlas, invitation.guild.clone(), 30.0, color));
                    });
                panel.spawn((InvitationLeft, label(atlas, "", 18.0, MUTED)));
                panel
                    .spawn((parts::row(12.0), Pickable::IGNORE))
                    .with_children(|buttons| {
                        text_button(buttons, atlas, "Accetta", parts::go_color())
                            .observe(on_click(Act::Accept(true)));
                        text_button(buttons, atlas, "Rifiuta", SLOT)
                            .observe(on_click(Act::Accept(false)));
                    });
            });
        });
}

pub(super) fn count(own: Res<OwnGuild>, mut texts: Query<&mut Text, With<InvitationLeft>>) {
    if let Some(invitation) = &own.invitation {
        let left = invitation.left.max(0.0).ceil();
        for mut text in &mut texts {
            set_text(&mut text, format!("{left:.0} s"));
        }
    }
}
