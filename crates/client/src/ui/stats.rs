//! Everything about our character: what it earned and its current values. It is
//! in the middle of the screen, or beside the inventory, so that changing
//! equipment is easy to compare.

use bevy::{input::InputSystems, prelude::*};

use super::{
    FAME, GOLD, INK, SLOT, TEXT,
    badges::{face_frame, face_node},
    chat::is_not_writing,
    framed, gold_text,
    inventory::InventoryWindow,
    label, number_text, scroll, set_text,
    style::{Surface, paper_text},
    text_button,
};
use crate::{
    actors::{ActorKind, Player},
    combat::{
        definition::Control,
        stats::{Sheet, Stat},
        status::Statuses,
    },
    fame::Fame,
    gold::Gold,
    items::{
        catalog::Slot, chest::AtChest, crafting::AtCrafter, inventory::Inventory, sack::AtSack,
        vault::AtVault,
    },
    mounts::Riding,
    online::LocalPlayer,
    render::{
        DrawSet,
        atlas::{Atlas, Frame, Sheet as Picture},
        frames::{FAME_ICON, GOLD_ICON},
        sprites::portrait,
    },
    state::AppState,
};

/// As wide as what is left beside the inventory, in a window of 1280 pixels.
const WIDTH: f32 = 590.0;

type Group = (&'static str, &'static [Stat]);

/// The values, in two columns.
const COLUMNS: [&[Group]; 2] = [
    &[
        ("Attacco", &[Stat::Damage, Stat::AttackSpeed, Stat::Threat]),
        ("Magia", &[Stat::Healing, Stat::Mana, Stat::ManaRegen]),
    ],
    &[
        (
            "Difesa",
            &[
                Stat::Health,
                Stat::HealthRegen,
                Stat::PhysicalDefence,
                Stat::MagicDefence,
            ],
        ),
        ("Movimento", &[Stat::Speed]),
    ],
];

#[derive(Resource, Default, Debug)]
pub struct StatsWindow {
    pub is_open: bool,
}

/// The whole screen, with the window somewhere in it.
#[derive(Component)]
struct Place;

#[derive(Component)]
enum Line {
    Fame,
    Gold,
    Value(Stat),
    Sources(Stat),
}

pub(super) struct StatsPlugin;

impl Plugin for StatsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<StatsWindow>()
            .add_systems(
                PreUpdate,
                close
                    .after(InputSystems)
                    .run_if(in_state(AppState::Playing))
                    .run_if(is_not_writing),
            )
            .add_systems(
                Update,
                (display, make_room, update)
                    .chain()
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut window: ResMut<StatsWindow>) {
    window.is_open = false;
}

pub(super) fn close(mut keys: ResMut<ButtonInput<KeyCode>>, mut window: ResMut<StatsWindow>) {
    // The same press must not close the inventory or open settings.
    if window.is_open && keys.clear_just_pressed(KeyCode::Escape) {
        window.is_open = false;
    }
}

fn display(
    mut commands: Commands,
    window: Res<StatsWindow>,
    atlas: Res<Atlas>,
    player: Single<&Player, With<LocalPlayer>>,
    drawn: Query<Entity, With<Place>>,
) {
    if !window.is_open {
        for entity in &drawn {
            commands.entity(entity).despawn();
        }
        return;
    }
    if !drawn.is_empty() {
        return;
    }
    commands
        .spawn((
            Place,
            Node {
                position_type: PositionType::Absolute,
                left: px(0),
                height: percent(100),
                padding: UiRect::axes(percent(1), percent(1)),
                ..default()
            },
            GlobalZIndex(2),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|root| {
            root.spawn(framed(
                Node {
                    width: px(WIDTH),
                    max_width: percent(100),
                    max_height: percent(100),
                    overflow: Overflow::clip(),
                    ..default()
                },
                Surface::Paper,
            ))
            .with_children(|window| {
                spawn_header(window, &atlas, &player.name);
                spawn_values(window, &atlas);
            });
        });
}

fn spawn_header(window: &mut ChildSpawnerCommands, atlas: &Atlas, name: &str) {
    let kind = ActorKind::Player;
    let name = if name.is_empty() {
        kind.def().name
    } else {
        name
    };
    let portrait = portrait(kind);
    window
        .spawn((
            Node {
                padding: UiRect::axes(px(10), px(6)),
                align_items: AlignItems::Center,
                column_gap: px(12),
                flex_shrink: 0.0,
                ..default()
            },
            Surface::Ribbon,
        ))
        .with_children(|header| {
            header.spawn(face_frame()).with_child((
                face_node(&portrait),
                atlas.picture(portrait.sheet, portrait.frame),
                Pickable::IGNORE,
            ));
            header
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|column| {
                    column.spawn(label(atlas, name, 30.0, TEXT));
                    column
                        .spawn(Node {
                            column_gap: px(18),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_earned(row, atlas, Line::Fame, &FAME_ICON[0][0], FAME);
                            spawn_earned(row, atlas, Line::Gold, &GOLD_ICON[0][0], GOLD);
                        });
                });
            text_button(header, atlas, "X", SLOT).observe(
                |_: On<PointerClick>, mut window: ResMut<StatsWindow>| {
                    window.is_open = false;
                },
            );
        });
}

fn spawn_earned(
    row: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    line: Line,
    icon: &Frame,
    color: Color,
) {
    row.spawn(Node {
        align_items: AlignItems::Center,
        column_gap: px(6),
        ..default()
    })
    .with_children(|earned| {
        earned.spawn((
            Node {
                width: px(27),
                height: px(27),
                ..default()
            },
            atlas.picture(Picture::Effects, icon),
            Pickable::IGNORE,
        ));
        earned.spawn((line, label(atlas, "", 24.0, color)));
    });
}

fn spawn_values(window: &mut ChildSpawnerCommands, atlas: &Atlas) {
    window
        .spawn((
            Node {
                column_gap: px(14),
                align_items: AlignItems::Start,
                overflow: Overflow::scroll_y(),
                min_height: px(0),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .observe(scroll)
        .with_children(|list| {
            for groups in COLUMNS {
                list.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        // Half of the window, however long the lines are.
                        flex_basis: px(0),
                        flex_grow: 1.0,
                        min_width: px(0),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|column| {
                    for (title, stats) in groups {
                        spawn_group(column, atlas, title, stats);
                    }
                });
            }
        });
}

fn spawn_group(column: &mut ChildSpawnerCommands, atlas: &Atlas, title: &str, stats: &[Stat]) {
    column
        .spawn((
            Node {
                margin: px(6).top(),
                padding: UiRect::axes(px(8), px(2)),
                flex_shrink: 0.0,
                ..default()
            },
            BackgroundColor(INK),
            Pickable::IGNORE,
        ))
        .with_child(label(atlas, title, 24.0, GOLD));
    for &stat in stats {
        for (line, size, above) in [(Line::Value(stat), 23.0, 4), (Line::Sources(stat), 18.0, 0)] {
            column.spawn((
                line,
                Node {
                    margin: px(above).top(),
                    flex_shrink: 0.0,
                    ..default()
                },
                paper_text(atlas, "", size),
            ));
        }
    }
}

type Visiting = Or<(With<AtChest>, With<AtVault>, With<AtSack>, With<AtCrafter>)>;

/// In the middle, or on the left when another window needs the room.
fn make_room(
    inventory: Res<InventoryWindow>,
    window: Single<&Window, With<bevy::window::PrimaryWindow>>,
    scale: Res<UiScale>,
    visiting: Query<(), (With<LocalPlayer>, Visiting)>,
    place: Single<&mut Node, With<Place>>,
) {
    let mut place = place.into_inner();
    let (across, down) = if inventory.is_open || !visiting.is_empty() {
        (JustifyContent::Start, AlignItems::Start)
    } else {
        (JustifyContent::Center, AlignItems::Center)
    };
    // Keep the sheet centred unless its right edge would cover the minimap.
    // Shortening the container by twice the overlap shifts its centre by one.
    let available = window.width() / scale.0;
    let right = px((WIDTH + 2.0 * super::WINDOW_RIGHT - available).clamp(0.0, super::WINDOW_RIGHT));
    if place.justify_content != across || place.align_items != down || place.right != right {
        place.right = right;
        place.justify_content = across;
        place.align_items = down;
    }
}

fn sources(
    stat: Stat,
    inventory: &Inventory,
    statuses: &Statuses,
    riding: Option<&Riding>,
) -> String {
    let base = stat.of(&ActorKind::Player.def().stats);
    let mut parts = vec![format!("Base {}", stat.show(base))];
    for item in Slot::ALL
        .into_iter()
        .filter_map(|slot| inventory.equipped(slot))
    {
        let def = item.def();
        let bonus = stat.of(&item.stats());
        if bonus != 0.0 {
            let tier = def.tier.map(|n| format!(" T{n}")).unwrap_or_default();
            parts.push(format!("{}{tier} {}", def.name, stat.show_bonus(bonus)));
        }
    }
    if stat == Stat::Speed
        && let Some(animal) = riding.map(|riding| riding.animal.def())
        && let Some(mount) = animal.mount
    {
        let bonus = mount.speed * 100.0;
        parts.push(format!("{} {bonus:+.0}%", animal.name));
    }
    let mut changes = Vec::new();
    for status in statuses.iter() {
        let change = stat.change(status.def) * f32::from(status.level());
        if change != 0.0 {
            let ignored =
                stat == Stat::Speed && change < 0.0 && statuses.is_immune_to(Control::Slow);
            let value = if ignored {
                "ignorato".to_owned()
            } else {
                format!("{:+.0}%", change * 100.0)
            };
            changes.push(format!("{} {value}", status.def.name));
        }
    }
    if !changes.is_empty() {
        let total = (statuses.multiplier(stat) - 1.0) * 100.0;
        parts.push(format!("Effetti {total:+.0}% ({})", changes.join(", ")));
    }
    parts.join("   ")
}

type Owner = (
    Ref<'static, Inventory>,
    Ref<'static, Sheet>,
    &'static Statuses,
    Option<&'static Riding>,
    Ref<'static, Gold>,
    Ref<'static, Fame>,
);

fn update(
    window: Res<StatsWindow>,
    player: Single<Owner, With<LocalPlayer>>,
    mut last: Local<Vec<(&'static str, u8)>>,
    mut lines: Query<(&Line, &mut Text)>,
) {
    if !window.is_open {
        return;
    }
    let (inventory, sheet, statuses, riding, gold, fame) = player.into_inner();
    // Expiration runs without marking Statuses changed, even online.
    let active = || statuses.iter().map(|s| (s.def.name, s.level()));
    if !window.is_changed()
        && !inventory.is_changed()
        && !sheet.is_changed()
        && !gold.is_changed()
        && !fame.is_changed()
        && last.iter().copied().eq(active())
    {
        return;
    }
    last.clear();
    last.extend(active());
    for (line, mut text) in &mut lines {
        let value = match *line {
            Line::Fame => number_text(fame.0) + " Fama",
            Line::Gold => gold_text(gold.0),
            Line::Value(stat) => {
                let value = stat.show(stat.now(&sheet, statuses));
                format!("{}: {value}", stat.name())
            }
            Line::Sources(stat) => sources(stat, &inventory, statuses, riding),
        };
        set_text(&mut text, value);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_value_has_its_group() {
        let grouped: Vec<_> = COLUMNS
            .into_iter()
            .flatten()
            .flat_map(|(_, stats)| stats.iter().copied())
            .collect();
        assert_eq!(grouped.len(), Stat::ALL.len());
        for stat in Stat::ALL {
            assert!(grouped.contains(&stat), "{stat:?}");
        }
    }
}
