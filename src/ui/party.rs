//! Who is on our side, and invitations to join a party.

use bevy::prelude::*;

use super::{GREEN, INK, RED, SLOT, TEXT, label, panel, text_button};
use crate::{
    battle::Team,
    config::INVITATION_TIME,
    online::LocalPlayer,
    render::atlas::Atlas,
    social::{Companion, Companions, Invitation, Party, SocialCommand},
    state::AppState,
};

const BAR: f32 = 150.0;

/// The invitation waiting for an answer, and the seconds left.
#[derive(Resource, Debug, Default)]
struct Pending(Option<(String, f32)>);

#[derive(Component)]
struct CompanionList;
#[derive(Component)]
struct InvitationPanel;

pub struct PartyPlugin;

impl Plugin for PartyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pending>()
            .add_systems(
                Update,
                (forget_companions, show_companions, receive, show_invitation)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut pending: ResMut<Pending>, mut companions: ResMut<Companions>) {
    pending.0 = None;
    companions.0.clear();
}

/// The server does not say that nobody is left: being alone is enough.
fn forget_companions(
    player: Single<(Has<Party>, Has<Team>), With<LocalPlayer>>,
    mut companions: ResMut<Companions>,
) {
    let (has_party, has_team) = *player;
    if !has_party && !has_team && !companions.0.is_empty() {
        companions.0.clear();
    }
}

fn show_companions(
    mut commands: Commands,
    atlas: Res<Atlas>,
    companions: Res<Companions>,
    drawn: Query<Entity, With<CompanionList>>,
) {
    if !companions.is_changed() {
        return;
    }
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if companions.0.is_empty() {
        return;
    }
    commands
        .spawn((
            CompanionList,
            Node {
                position_type: PositionType::Absolute,
                left: px(14),
                top: px(128),
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|list| {
            for companion in &companions.0 {
                spawn_companion(list, &atlas, companion);
            }
        });
}

fn spawn_companion(list: &mut ChildSpawnerCommands, atlas: &Atlas, companion: &Companion) {
    let color = if companion.health > 0.0 { TEXT } else { RED };
    list.spawn((
        Node {
            width: px(BAR + 12.0),
            padding: UiRect::axes(px(6), px(3)),
            flex_direction: FlexDirection::Column,
            ..default()
        },
        BackgroundColor(INK.with_alpha(0.72)),
        Pickable::IGNORE,
    ))
    .with_children(|row| {
        row.spawn(label(atlas, companion.name.clone(), 19.0, color));
        row.spawn((
            Node {
                width: px(BAR),
                height: px(6),
                ..default()
            },
            BackgroundColor(SLOT),
            Pickable::IGNORE,
        ))
        .with_child((
            Node {
                width: percent(companion.health * 100.0),
                height: percent(100),
                ..default()
            },
            BackgroundColor(GREEN),
            Pickable::IGNORE,
        ));
    });
}

fn receive(time: Res<Time>, mut news: MessageReader<Invitation>, mut pending: ResMut<Pending>) {
    if let Some(invitation) = news.read().last() {
        pending.0 = Some((invitation.from.clone(), INVITATION_TIME));
    }
    let left = pending.0.as_ref().map(|(_, left)| left - time.delta_secs());
    match left {
        Some(left) if left <= 0.0 => pending.0 = None,
        Some(left) => {
            if let Some((_, time)) = &mut pending.bypass_change_detection().0 {
                *time = left;
            }
        }
        None => {}
    }
}

fn show_invitation(
    mut commands: Commands,
    atlas: Res<Atlas>,
    pending: Res<Pending>,
    drawn: Query<Entity, With<InvitationPanel>>,
) {
    if !pending.is_changed() {
        return;
    }
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let Some((from, _)) = &pending.0 else {
        return;
    };
    commands
        .spawn((
            InvitationPanel,
            Node {
                position_type: PositionType::Absolute,
                top: px(150),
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
                let text = format!("{from} ti invita nel gruppo");
                panel.spawn(label(&atlas, text, 26.0, TEXT));
                panel
                    .spawn((
                        Node {
                            column_gap: px(12),
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|buttons| {
                        for (text, color, accepts) in
                            [("Accetta", GREEN, true), ("Rifiuta", SLOT, false)]
                        {
                            text_button(buttons, &atlas, text, color).observe(
                                move |_: On<PointerClick>,
                                      mut pending: ResMut<Pending>,
                                      mut commands: MessageWriter<SocialCommand>| {
                                    pending.0 = None;
                                    commands.write(SocialCommand::Answer { accepts });
                                },
                            );
                        }
                    });
            });
        });
}
