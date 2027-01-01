//! The panel of the territory, at the top of the screen: who owns it, how far
//! the siege has got and what can be done from here. It makes room for the bar
//! of a boss, and it is not there during a battle.

use bevy::prelude::*;

use super::{
    GOLD, GREEN, INK, RED, SLOT, TEXT,
    hud::{DragonBar, DragonReturn},
    label, set_text,
    skin::Skin,
    statuses::TopCentre,
    style::{Surface, bar_frame},
    text_button,
};
use crate::{
    actors::{Player, Position, player::PlayerCommand},
    battle::Team,
    combat::{damage::Dead, spells::StatusId, status::Statuses},
    input::Building,
    items::{catalog::ItemId, inventory::Inventory},
    mounts::Riding,
    online::LocalPlayer,
    render::{atlas::Atlas, territory::side_color},
    siege::{Banner, Claiming, Phase, Side, Territory},
    state::AppState,
    world::{grid::Map, territory::CORE_HEALTH},
};

/// Pixels from the top: as high as it can be, not to cover the ground where one
/// clicks.
const TOP: f32 = 8.0;
/// Pixels from the top while the bar of a boss and its statuses are there, or
/// the line that takes their place.
const UNDER_BOSS: f32 = 124.0;
const CORE_BAR: f32 = 220.0;

/// What is shown or hidden on its own.
#[derive(Component, Clone, Copy, PartialEq)]
enum Part {
    Panel,
    Owner,
    Phase,
    Core,
    CoreBar,
    CoreFill,
    Claim,
    Banner,
    Declare,
    Raise,
    Lower,
    TakeOver,
    Build,
}

pub struct SiegeInterfacePlugin;

impl Plugin for SiegeInterfacePlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn)
            .add_systems(OnExit(AppState::Playing), forget)
            .add_systems(
                Update,
                (forget_building, update, make_room)
                    .chain()
                    .run_if(in_state(AppState::Playing)),
            );
    }
}

fn spawn(mut commands: Commands, atlas: Res<Atlas>) {
    let row = || Node {
        column_gap: px(10),
        align_items: AlignItems::Center,
        justify_content: JustifyContent::Center,
        ..default()
    };
    commands
        .spawn((
            Part::Panel,
            Node {
                position_type: PositionType::Absolute,
                top: px(TOP),
                width: percent(100),
                justify_content: JustifyContent::Center,
                display: Display::None,
                ..default()
            },
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen
                .spawn((
                    TopCentre,
                    Node {
                        padding: UiRect::axes(px(16), px(8)),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: px(4),
                        ..default()
                    },
                    BackgroundColor(INK.with_alpha(0.92)),
                    Surface::Trim,
                ))
                .with_children(|panel| {
                    panel.spawn((Part::Owner, label(&atlas, "", 21.0, GOLD)));
                    panel.spawn((Part::Phase, label(&atlas, "", 21.0, TEXT)));
                    panel.spawn((Part::Core, label(&atlas, "", 18.0, TEXT)));
                    panel.spawn((
                        Part::CoreBar,
                        Node {
                            width: px(CORE_BAR),
                            height: px(10),
                            margin: UiRect::vertical(px(3)),
                            ..default()
                        },
                        Pickable::IGNORE,
                        children![
                            bar_frame(),
                            (
                                Part::CoreFill,
                                Node {
                                    width: percent(100),
                                    height: percent(100),
                                    ..default()
                                },
                                Skin::Foe,
                                Pickable::IGNORE,
                            )
                        ],
                    ));
                    panel.spawn((Part::Claim, label(&atlas, "", 18.0, GOLD)));
                    panel.spawn((Part::Banner, label(&atlas, "", 18.0, TEXT)));
                    panel.spawn(row()).with_children(|buttons| {
                        for (part, text, command, color) in [
                            (
                                Part::Declare,
                                "Dichiara assedio",
                                PlayerCommand::DeclareSiege,
                                RED,
                            ),
                            (
                                Part::Raise,
                                "Attiva stendardo",
                                PlayerCommand::RaiseBanner,
                                GREEN,
                            ),
                            (
                                Part::Lower,
                                "Abbassa stendardo",
                                PlayerCommand::RaiseBanner,
                                SLOT,
                            ),
                            (Part::TakeOver, "Rivendica", PlayerCommand::Claim, RED),
                        ] {
                            text_button(buttons, &atlas, text, color)
                                .insert(part)
                                .observe(
                                    move |_: On<PointerClick>,
                                          mut commands: MessageWriter<PlayerCommand>| {
                                        commands.write(command);
                                    },
                                );
                        }
                    });
                    spawn_building(panel, &atlas, row());
                });
        });
}

/// The question before a piece is built on the slot that was clicked.
fn spawn_building(panel: &mut ChildSpawnerCommands, atlas: &Atlas, row: Node) {
    panel.spawn((Part::Build, row)).with_children(|row| {
        row.spawn((Part::Build, label(atlas, "", 18.0, GOLD)));
        text_button(row, atlas, "Costruisci", GREEN).observe(
            |_: On<PointerClick>,
             mut building: ResMut<Building>,
             mut commands: MessageWriter<PlayerCommand>| {
                if let Some(slot) = building.0.take() {
                    commands.write(PlayerCommand::Build(slot));
                }
            },
        );
        text_button(row, atlas, "Annulla", SLOT)
            .observe(|_: On<PointerClick>, mut building: ResMut<Building>| building.0 = None);
    });
}

fn forget(mut building: ResMut<Building>) {
    building.0 = None;
}

fn make_room(
    boss: Query<&Visibility, With<DragonBar>>,
    news: Query<&Text, With<DragonReturn>>,
    mut panels: Query<(&Part, &mut Node)>,
) {
    let is_taken = boss.iter().any(|shown| *shown != Visibility::Hidden)
        || news.iter().any(|news| !news.is_empty());
    let top = px(if is_taken { UNDER_BOSS } else { TOP });
    for (part, mut node) in &mut panels {
        if *part == Part::Panel && node.top != top {
            node.top = top;
        }
    }
}

/// The question goes away with Esc, when the slot cannot be built any more and
/// when its builder walks off the clearing.
fn forget_building(
    keys: Res<ButtonInput<KeyCode>>,
    map: Res<Map>,
    territory: Res<Territory>,
    player: Single<(&Position, Option<&Side>), With<LocalPlayer>>,
    mut building: ResMut<Building>,
) {
    let Some(slot) = building.0 else {
        return;
    };
    let (position, side) = *player;
    let is_near = map.plot.is_some_and(|plot| plot.contains(position.0));
    if keys.just_pressed(KeyCode::Escape)
        || !is_near
        || territory.may_build(side.copied(), slot).is_err()
    {
        building.0 = None;
    }
}

type Me<'w, 's> = Single<
    'w,
    's,
    (
        &'static Position,
        Option<&'static Side>,
        &'static Inventory,
        &'static Statuses,
        (
            Has<Banner>,
            Has<Claiming>,
            Has<Dead>,
            Has<Riding>,
            Has<Team>,
        ),
    ),
    With<LocalPlayer>,
>;

/// What one part says, if it is there at all.
fn text_of(
    part: Part,
    territory: &Territory,
    side: Option<Side>,
    levels: u8,
    claimant: Option<(&str, f32)>,
    building: Option<(u8, u32)>,
) -> Option<(String, Color)> {
    let decisive = matches!(territory.phase, Phase::Decisive { .. });
    match part {
        Part::Owner => {
            let owner = territory.owner;
            let text = format!("Territorio dei {}", owner.name());
            Some((text, side_color(owner)))
        }
        Part::Phase => {
            let name = match territory.phase {
                Phase::Peace => return Some(("Pace".to_owned(), TEXT)),
                Phase::Preparation { .. } => "Preparazione",
                Phase::Breach { .. } => "Breccia",
                Phase::Interval { .. } => "Intervallo",
                Phase::Decisive { .. } => "Scontro decisivo",
            };
            let left = territory.phase.left().ceil() as u32;
            let attacker = territory.phase.attacker()?;
            let (minutes, seconds) = (left / 60, left % 60);
            let text = format!(
                "{name} {minutes}:{seconds:02}   Attaccano i {}",
                attacker.name()
            );
            Some((text, side_color(attacker)))
        }
        Part::Core => {
            let text = format!("Nucleo {:.0}/{CORE_HEALTH:.0}", territory.core);
            decisive.then_some((text, TEXT))
        }
        Part::Claim => claimant.map(|(name, progress)| {
            let part = (progress * 100.0).floor();
            (format!("{name} sta rivendicando: {part:.0}%"), GOLD)
        }),
        Part::Banner => side.map(|_| {
            let most = StatusId::Bannered.def().max_stacks;
            (format!("Stendardi: {levels}/{most}"), TEXT)
        }),
        Part::Build => building.and_then(|(slot, carried)| {
            let kind = territory.may_build(side, slot).ok()?;
            let (material, count) = kind.cost();
            let name = material.def().name;
            let text = format!("Costruire qui? {count} {name} (ne hai {carried})");
            Some((text, GOLD))
        }),
        _ => None,
    }
}

fn update(
    map: Res<Map>,
    territory: Res<Territory>,
    building: Res<Building>,
    me: Me,
    claims: Query<(&Player, &Claiming)>,
    mut nodes: Query<(&Part, &mut Node)>,
    mut texts: Query<(&Part, &mut Text, &mut TextColor)>,
) {
    let (position, side, inventory, statuses, (has_banner, is_claiming, is_dead, is_riding, team)) =
        *me;
    let side = side.copied();
    let is_near = map.plot.is_some_and(|plot| plot.contains(position.0));
    // The people of the two sides follow a siege from anywhere.
    let is_involved = side.is_some() && territory.phase != Phase::Peace;
    let is_shown = map.plot.is_some() && !team && (is_near || is_involved);

    let levels = statuses.level_of(StatusId::Bannered.def());
    // The claim that has got farthest.
    let claimant = claims
        .iter()
        .map(|(player, claiming)| (player.name.as_str(), claiming.progress()))
        .max_by(|a, b| a.1.total_cmp(&b.1));
    let asked = building.0.and_then(|slot| {
        let (material, _) = territory.may_build(side, slot).ok()?.cost();
        Some((slot, inventory.count(material)))
    });
    let has_item = inventory.count(ItemId::FieldBanner) > 0;
    let text = |part| text_of(part, &territory, side, levels, claimant, asked);

    for (part, mut node) in &mut nodes {
        let shows = match part {
            Part::Panel => is_shown,
            Part::CoreBar | Part::CoreFill => matches!(territory.phase, Phase::Decisive { .. }),
            Part::Declare => is_near && !is_dead && has_item && territory.may_declare(side).is_ok(),
            Part::Raise => side.is_some() && has_item && !has_banner && !is_dead && !is_riding,
            Part::Lower => has_banner,
            Part::TakeOver => {
                is_near
                    && !is_dead
                    && !is_claiming
                    && has_banner
                    && has_item
                    && territory.may_claim(side).is_ok()
            }
            Part::Build => asked.is_some(),
            part => text(*part).is_some(),
        };
        // The question takes the place of the other buttons: a panel that grew
        // under the mouse would cover the slot that waits for the second click.
        let is_order = matches!(
            part,
            Part::Declare | Part::Raise | Part::Lower | Part::TakeOver
        );
        let shows = shows && !(is_order && asked.is_some());
        let display = if shows { Display::Flex } else { Display::None };
        if node.display != display {
            node.display = display;
        }
        if *part == Part::CoreFill {
            let width = percent((territory.core / CORE_HEALTH * 100.0).round());
            if node.width != width {
                node.width = width;
            }
        }
    }
    for (part, mut shown, mut color) in &mut texts {
        if let Some((value, wanted)) = text(*part) {
            set_text(&mut shown, value);
            color.set_if_neq(TextColor(wanted));
        }
    }
}
