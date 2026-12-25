//! Who is on our side, in a window that can be dragged around, and invitations
//! to join a party.

use bevy::{prelude::*, window::PrimaryWindow};

use super::{
    EDGE, GOLD, GREEN, INK, PANEL, RED, SLOT, TEXT, label, panel, set_text, shown, text_button,
};
use crate::{
    actors::Player,
    battle::Team,
    combat::damage::Health,
    config::{INVITATION_TIME, PARTY_SIZE},
    online::LocalPlayer,
    render::atlas::Atlas,
    settings::Settings,
    social::{Companion, Companions, Invitation, Party, SocialCommand},
    state::AppState,
};

const WIDTH: f32 = 190.0;

/// The invitation waiting for an answer, and the seconds left.
#[derive(Resource, Debug, Default)]
struct Pending(Option<(String, f32)>);

#[derive(Component, Default)]
pub struct PartyWindow {
    /// Top left corner on the screen.
    place: IVec2,
    /// Where it was when the mouse started to drag it.
    grabbed_at: Option<IVec2>,
}

#[derive(Component)]
struct Title;
#[derive(Component)]
struct LeaveButton;
/// Names in the list, in order.
#[derive(Component, Default)]
struct People(Vec<String>);
#[derive(Component)]
struct PersonName(usize);
#[derive(Component)]
struct PersonFill(usize);
#[derive(Component)]
struct InvitationPanel;

pub struct PartyPlugin;

impl Plugin for PartyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pending>()
            .add_systems(
                Update,
                (
                    forget_companions,
                    show_people,
                    place_window,
                    receive,
                    show_invitation,
                )
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnEnter(AppState::Playing), spawn_window)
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

/// The window is always there, hidden for who is alone: it must not be made
/// again while somebody drags it.
fn spawn_window(mut commands: Commands, atlas: Res<Atlas>) {
    let mut window = commands.spawn((
        PartyWindow::default(),
        Node {
            position_type: PositionType::Absolute,
            width: px(WIDTH),
            border: px(2).all(),
            padding: px(6).all(),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..default()
        },
        BackgroundColor(PANEL.with_alpha(0.9)),
        BorderColor::all(EDGE),
        Visibility::Hidden,
        DespawnOnExit(AppState::Playing),
    ));
    window.observe(grab).observe(drag).observe(keep_place);
    window.with_children(|window| {
        window
            .spawn((
                Node {
                    height: px(26),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|header| {
                header.spawn((Title, label(&atlas, "", 21.0, GOLD)));
                text_button(header, &atlas, "Esci", SLOT)
                    .insert(LeaveButton)
                    .observe(
                        |_: On<PointerClick>, mut commands: MessageWriter<SocialCommand>| {
                            commands.write(SocialCommand::LeaveParty);
                        },
                    )
                    // Moving the window from here would end with a click.
                    .observe(|mut drag: On<PointerDrag>| drag.propagate(false));
            });
        window.spawn((
            People::default(),
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(5),
                ..default()
            },
            Pickable::IGNORE,
        ));
    });
}

fn grab(drag: On<PointerDragStart>, settings: Res<Settings>, mut window: Single<&mut PartyWindow>) {
    if drag.button == PointerButton::Primary {
        window.grabbed_at = Some(settings.party_window);
    }
}

fn drag(
    drag: On<PointerDrag>,
    scale: Res<UiScale>,
    window: Single<&PartyWindow>,
    mut settings: ResMut<Settings>,
) {
    if let Some(start) = window.grabbed_at {
        // Saved only at the end.
        settings.bypass_change_detection().party_window =
            start + (drag.distance / scale.0).round().as_ivec2();
    }
}

fn keep_place(
    _: On<PointerDragEnd>,
    mut window: Single<&mut PartyWindow>,
    mut settings: ResMut<Settings>,
) {
    if window.grabbed_at.take().is_some() {
        // Without the part that went out of the screen.
        settings.party_window = window.place;
    }
}

/// Where the person wants it, but always whole on the screen.
fn place_window(
    screen: Single<&Window, With<PrimaryWindow>>,
    scale: Res<UiScale>,
    settings: Res<Settings>,
    window: Single<(&mut PartyWindow, &mut Node, &ComputedNode)>,
) {
    let (mut window, mut node, computed) = window.into_inner();
    let size = computed.size() * computed.inverse_scale_factor();
    let free = (screen.size() / scale.0 - size).floor().as_ivec2();
    let place = settings.party_window.min(free).max(IVec2::ZERO);
    if window.place != place || node.left == Val::Auto {
        window.place = place;
        node.left = px(place.x);
        node.top = px(place.y);
    }
}

type Seen<'w, 's> = Query<
    'w,
    's,
    (
        &'static Player,
        &'static Health,
        Has<LocalPlayer>,
        Has<Team>,
    ),
>;

/// Names and health, starting from oneself.
fn show_people(
    mut commands: Commands,
    atlas: Res<Atlas>,
    companions: Res<Companions>,
    seen: Seen,
    window: Single<&mut Visibility, With<PartyWindow>>,
    mut title: Single<&mut Text, With<Title>>,
    mut leave: Single<&mut Node, (With<LeaveButton>, Without<PersonFill>)>,
    people: Single<(Entity, &mut People)>,
    mut names: Query<(&PersonName, &mut TextColor)>,
    mut fills: Query<(&PersonFill, &mut Node)>,
) {
    let me = seen.iter().find(|(_, _, is_me, _)| *is_me);
    let Some((me, my_health, _, is_in_battle)) = me else {
        return;
    };
    let mut visibility = window.into_inner();
    visibility.set_if_neq(shown(!companions.0.is_empty()));
    if companions.0.is_empty() {
        return;
    }
    // The news about companions arrive once per second: who is near is known
    // better.
    let health_of = |companion: &Companion| {
        seen.iter()
            .find(|(player, ..)| player.name == companion.name)
            .map_or(companion.health, |(_, health, ..)| health.fraction())
    };
    let present: Vec<(&str, f32)> = [(me.name.as_str(), my_health.fraction())]
        .into_iter()
        .chain(
            companions
                .0
                .iter()
                .map(|companion| (companion.name.as_str(), health_of(companion))),
        )
        .collect();

    let count = present.len();
    let text = if is_in_battle {
        format!("Squadra ({count})")
    } else {
        format!("Gruppo ({count}/{PARTY_SIZE})")
    };
    set_text(&mut title, text);
    // One leaves the battle with its own button.
    let display = if is_in_battle {
        Display::None
    } else {
        Display::Flex
    };
    if leave.display != display {
        leave.display = display;
    }

    let (list, mut people) = people.into_inner();
    if !people.0.iter().eq(present.iter().map(|(name, _)| *name)) {
        people.0 = present.iter().map(|(name, _)| (*name).to_owned()).collect();
        let mut list = commands.entity(list);
        list.despawn_children();
        list.with_children(|list| {
            for (index, (name, health)) in present.iter().enumerate() {
                spawn_person(list, &atlas, index, name, *health);
            }
        });
        return;
    }
    for (name, mut color) in &mut names {
        if let Some((_, health)) = present.get(name.0) {
            color.set_if_neq(TextColor(person_color(name.0, *health)));
        }
    }
    for (fill, mut node) in &mut fills {
        if let Some((_, health)) = present.get(fill.0) {
            let width = percent(health * 100.0);
            if node.width != width {
                node.width = width;
            }
        }
    }
}

/// The first is oneself, who has fallen is red.
fn person_color(index: usize, health: f32) -> Color {
    match index {
        _ if health <= 0.0 => RED,
        0 => GOLD,
        _ => TEXT,
    }
}

fn spawn_person(
    list: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    index: usize,
    name: &str,
    health: f32,
) {
    list.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|row| {
        row.spawn((
            PersonName(index),
            label(atlas, name, 19.0, person_color(index, health)),
            TextLayout::no_wrap(),
        ));
        row.spawn((
            Node {
                height: px(9),
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
        ))
        .with_child((
            PersonFill(index),
            Node {
                width: percent(health * 100.0),
                height: percent(100),
                border: px(2).top(),
                ..default()
            },
            BackgroundColor(GREEN),
            BorderColor::all(GREEN.lighter(0.12)),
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
