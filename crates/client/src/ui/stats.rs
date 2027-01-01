//! Everything about our character: what it earned and its current values. It is
//! in the middle of the screen, or beside the inventory, so that changing
//! equipment is easy to compare.

use bevy::{input::InputSystems, prelude::*};

use super::{
    FAME, GOLD, INK, SLOT, TEXT,
    badges::{face_frame, face_metal, face_node, face_place},
    chat::is_not_writing,
    framed, gold_text,
    inventory::InventoryPanel,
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
    items::{catalog::Slot, inventory::Inventory},
    mounts::Riding,
    online::LocalPlayer,
    render::{
        DrawSet,
        atlas::{Atlas, Frame, Sheet as Picture},
        frames::{FAME_ICON, GOLD_ICON},
        portraits,
        scene::{people::Solid, shapes::Hero},
    },
    state::AppState,
};

const WIDTH: f32 = 402.0;

type Group = (&'static str, &'static [Stat]);

/// The values, in two columns.
const COLUMNS: [&[Group]; 2] = [
    &[
        ("Attacco", &[Stat::Damage, Stat::AttackSpeed, Stat::Threat]),
        ("Magia", &[Stat::Mana, Stat::ManaRegen]),
        ("Cure", &[Stat::Healing]),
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
                (display, update)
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
    player: Single<(&Player, Option<&Solid>), With<LocalPlayer>>,
    inventory: Query<Entity, With<InventoryPanel>>,
    mut tabs: Query<&mut Node, With<super::inventory::StatsTab>>,
    drawn: Query<Entity, With<Place>>,
) {
    for mut tab in &mut tabs {
        let mode = if window.is_open {
            Display::None
        } else {
            Display::Flex
        };
        if tab.display != mode {
            tab.display = mode;
        }
    }
    if !window.is_open {
        for entity in &drawn {
            commands.entity(entity).despawn();
        }
        return;
    }
    if !drawn.is_empty() {
        return;
    }
    let Some(inventory) = inventory.iter().next() else {
        return;
    };
    let (player, solid) = *player;
    commands
        .spawn((
            Place,
            Node {
                position_type: PositionType::Absolute,
                right: percent(100),
                top: px(0),
                width: px(WIDTH),
                max_height: percent(100),
                ..default()
            },
            GlobalZIndex(2),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
            ChildOf(inventory),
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
                spawn_header(window, &atlas, &player.name, solid.and_then(Solid::hero));
                spawn_values(window, &atlas);
            });
        });
}

fn spawn_header(window: &mut ChildSpawnerCommands, atlas: &Atlas, name: &str, hero: Option<Hero>) {
    let kind = ActorKind::Player;
    let name = if name.is_empty() {
        kind.def().name
    } else {
        name
    };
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
            header
                .spawn(face_frame())
                .insert(Node {
                    margin: px(6).all(),
                    ..face_place()
                })
                .with_child((
                    face_node(),
                    atlas.picture(Picture::Portraits, portraits::face(kind, hero)),
                    Pickable::IGNORE,
                ))
                .with_child(face_metal());
            header
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    flex_grow: 1.0,
                    ..default()
                })
                .with_children(|column| {
                    column.spawn((Text::new(name), atlas.interface_font(24.0), TextColor(TEXT)));
                    column
                        .spawn(Node {
                            flex_direction: FlexDirection::Column,
                            row_gap: px(3),
                            ..default()
                        })
                        .with_children(|row| {
                            spawn_earned(row, atlas, Line::Fame, &FAME_ICON[0][0], FAME);
                            spawn_earned(row, atlas, Line::Gold, &GOLD_ICON[0][0], GOLD);
                        });
                });
            text_button(header, atlas, "Chiudi", SLOT).observe(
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
                width: px(18),
                height: px(18),
                ..default()
            },
            atlas.picture(Picture::Icons, icon),
            Pickable::IGNORE,
        ));
        earned.spawn((
            line,
            Text::new(""),
            atlas.interface_font(20.0),
            TextColor(color),
            TextLayout::no_wrap(),
        ));
    });
}

fn spawn_values(window: &mut ChildSpawnerCommands, atlas: &Atlas) {
    window
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                overflow: Overflow::scroll_y(),
                min_height: px(0),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .observe(scroll)
        .with_children(|list| {
            for &(title, stats) in COLUMNS.into_iter().flatten() {
                spawn_group(list, atlas, title, stats);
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
            Surface::Trim,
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
    mut lines: Query<(Ref<Line>, &mut Text)>,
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
        && !lines.iter().any(|(line, _)| line.is_added())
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
