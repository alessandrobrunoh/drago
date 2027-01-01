//! Who is on our side, in a window that can be dragged around, and invitations
//! to join a party.

use bevy::{picking::hover::Hovered, prelude::*, window::PrimaryWindow};

use super::{
    GOLD, GREEN, MUTED, PANEL, RED, SLOT, TEXT, label,
    minimap::Area,
    panel, set_text, shown,
    skin::Skin,
    style::{INNER, Surface, bar_frame},
    text_button,
};
use crate::{
    actors::{Player, Position, player::PlayerCommand},
    battle::Team,
    combat::{
        cast::Aim,
        damage::{Dead, Health},
        definition::{Side, Targeting},
    },
    config::{INVITATION_TIME, PARTY_SIZE},
    dungeons::Slot,
    input::{Aiming, Anchor, Notice, Pointer, cast},
    items::inventory::Inventory,
    mounts::Riding,
    online::LocalPlayer,
    render::{atlas::Atlas, dungeons::Unseen},
    selection::{Selection, Tracked},
    settings::Settings,
    social::{Companion, Companions, Invitation, Party, SocialCommand},
    state::AppState,
    world::island::is_in_the_sky,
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
/// The row of somebody: a click chooses them, and a spell for allies cast with
/// the mouse here is for them.
#[derive(Component)]
pub struct Person(pub String);
#[derive(Component)]
struct PersonName(usize);
/// Where who is in another part of the world is.
#[derive(Component)]
struct PersonPlace(usize);
#[derive(Component)]
struct PersonFill(usize);
#[derive(Component)]
struct InvitationPanel;
#[derive(Component)]
struct InvitationTime;

pub struct PartyPlugin;

impl Plugin for PartyPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Pending>()
            .add_systems(
                Update,
                (
                    forget_companions,
                    show_people,
                    (light_chosen, show_places),
                    place_window,
                    receive,
                    show_invitation,
                    show_time,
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
            padding: px(8).all(),
            flex_direction: FlexDirection::Column,
            row_gap: px(5),
            ..default()
        },
        BackgroundColor(PANEL.with_alpha(0.9)),
        Surface::Trim,
        Visibility::Hidden,
        DespawnOnExit(AppState::Playing),
    ));
    window.observe(grab).observe(drag).observe(keep_place);
    window.with_children(|window| {
        window
            .spawn((
                Node {
                    height: px(32),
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
        _ if health <= 0.0 => RED.lighter(0.24),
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
    // What drags the window goes up to it from here.
    list.spawn((
        Person(name.to_owned()),
        Hovered::default(),
        Node {
            flex_direction: FlexDirection::Column,
            overflow: Overflow::clip(),
            border_radius: INNER,
            ..default()
        },
        BackgroundColor(Color::NONE),
    ))
    .observe(choose)
    .with_children(|row| {
        row.spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(6),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|line| {
            line.spawn((
                PersonName(index),
                label(atlas, name, 19.0, person_color(index, health)),
                TextLayout::no_wrap(),
            ));
            line.spawn((
                PersonPlace(index),
                label(atlas, "", 18.0, MUTED),
                TextLayout::no_wrap(),
            ));
        });
        row.spawn((
            Node {
                height: px(9),
                // Room for the metal, that the row would cut.
                margin: UiRect::axes(px(5), px(3)),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|bar| {
            bar.spawn(bar_frame());
            bar.spawn((
                PersonFill(index),
                Node {
                    width: percent(health * 100.0),
                    height: percent(100),
                    ..default()
                },
                Skin::Life,
                Pickable::IGNORE,
            ));
        });
    });
}

/// A click on a name: it casts the spell being aimed, if it is for allies, or
/// else chooses who has that name. The second click lets them go.
fn choose(
    click: On<PointerClick>,
    rows: Query<&Person>,
    window: Single<&PartyWindow>,
    settings: Res<Settings>,
    pointer: Res<Pointer>,
    me: Single<(&Player, &Inventory, Has<Riding>), With<LocalPlayer>>,
    people: Query<(Entity, &Player), (Without<LocalPlayer>, Without<Unseen>, Without<Dead>)>,
    (mut aiming, mut anchor): (ResMut<Aiming>, ResMut<Anchor>),
    mut selection: ResMut<Selection>,
    mut tracked: ResMut<Tracked>,
    mut commands: MessageWriter<PlayerCommand>,
    mut notices: MessageWriter<Notice>,
) {
    let Ok(person) = rows.get(click.event_target()) else {
        return;
    };
    // The window was moved from here: nobody was clicked.
    let was_dragged = window
        .grabbed_at
        .is_some_and(|start| (settings.party_window - start).abs().max_element() > 4);
    if click.button != PointerButton::Primary || was_dragged {
        return;
    }
    let (me, inventory, is_riding) = *me;
    let rune = inventory.weapon_rune(is_riding);
    if let Some(spell) = aiming.0
        && let def = spell.runic_def(rune)
        && def.affects(Side::Allied)
    {
        let aim = if def.targeting != Targeting::TwoPoints {
            pointer.aim(def)
        } else {
            let Some(at) = pointer.named_point() else {
                notices.write(Notice("Compagno troppo lontano"));
                return;
            };
            // The name is one point: the first one if there is none yet, or
            // else the second, which gives the direction.
            let Some(first) = anchor.0 else {
                anchor.0 = Some(at);
                return;
            };
            Ok(Aim {
                point: first,
                second_point: Some(at),
                unit: None,
            })
        };
        if aim.is_ok() {
            aiming.0 = None;
        }
        cast(spell, aim, &mut commands, &mut notices);
        return;
    }
    if person.0 == me.name {
        return;
    }
    let found = people.iter().find(|(_, player)| player.name == person.0);
    let entity = found.map(|(entity, _)| entity);
    if tracked.name.as_ref() == Some(&person.0) {
        *tracked = Tracked::default();
        if entity.is_some() && selection.0 == entity {
            selection.0 = None;
        }
    } else {
        tracked.name = Some(person.0.clone());
        tracked.is_target = true;
        selection.0 = entity;
    }
}

fn light_chosen(tracked: Res<Tracked>, mut rows: Query<(&Person, &Hovered, &mut BackgroundColor)>) {
    for (person, hovered, mut color) in &mut rows {
        let wanted = if tracked.name.as_ref() == Some(&person.0) {
            GOLD.with_alpha(0.3)
        } else if hovered.get() {
            TEXT.with_alpha(0.12)
        } else {
            Color::NONE
        };
        color.set_if_neq(BackgroundColor(wanted));
    }
}

/// On the map there is no way that leads to who is in another area.
fn show_places(
    companions: Res<Companions>,
    me: Single<&Position, With<LocalPlayer>>,
    mut places: Query<(&PersonPlace, &mut Text)>,
) {
    for (place, mut text) in &mut places {
        // The first one is oneself.
        let companion = place.0.checked_sub(1).and_then(|at| companions.0.get(at));
        let value = companion.map_or("", |companion| place_of(companion.position, me.0));
        set_text(&mut text, value.to_owned());
    }
}

/// Empty for who is in the same area.
fn place_of(at: Vec2, me: Vec2) -> &'static str {
    if Area::around(at) == Area::around(me) {
        ""
    } else if is_in_the_sky(at) {
        "in battaglia"
    } else if Slot::at(at).is_some() {
        "in un dungeon"
    } else {
        "nel mondo"
    }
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

/// Apart from the window, which must not be made again under the mouse.
fn show_time(pending: Res<Pending>, mut texts: Query<&mut Text, With<InvitationTime>>) {
    if let Some((_, left)) = &pending.0 {
        for mut text in &mut texts {
            let left = left.max(0.0).ceil();
            set_text(&mut text, format!("Secondi per rispondere: {left:.0}"));
        }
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
                panel.spawn((InvitationTime, label(&atlas, "", 18.0, MUTED)));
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
