//! Current values beside the inventory, so changing equipment is easy to compare.

use bevy::{input::InputSystems, prelude::*};

use super::{
    GOLD, MUTED, SLOT, TEXT, chat::is_not_writing, gold_text, label, panel, scroll, set_text,
    text_button,
};
use crate::{
    actors::ActorKind,
    combat::{
        definition::Control,
        stats::{Sheet, Stat},
        status::Statuses,
    },
    gold::Gold,
    items::{catalog::Slot, inventory::Inventory},
    mounts::Riding,
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    state::AppState,
};

#[derive(Resource, Default, Debug)]
pub struct StatsWindow {
    pub is_open: bool,
}

#[derive(Component)]
struct WindowFrame;

#[derive(Component)]
enum Line {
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
    drawn: Query<Entity, With<WindowFrame>>,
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
            WindowFrame,
            panel(Node {
                position_type: PositionType::Absolute,
                left: percent(1),
                top: percent(2),
                width: px(510),
                max_width: percent(98),
                max_height: percent(96),
                overflow: Overflow::clip(),
                ..default()
            }),
            GlobalZIndex(2),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|window| {
            window
                .spawn(Node {
                    justify_content: JustifyContent::SpaceBetween,
                    align_items: AlignItems::Center,
                    ..default()
                })
                .with_children(|header| {
                    header.spawn(label(&atlas, "Statistiche", 30.0, GOLD));
                    header.spawn(label(&atlas, "Rotella: scorri", 18.0, MUTED));
                    text_button(header, &atlas, "X", SLOT).observe(
                        |_: On<PointerClick>, mut window: ResMut<StatsWindow>| {
                            window.is_open = false;
                        },
                    );
                });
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
                    list.spawn((
                        Line::Gold,
                        Node {
                            flex_shrink: 0.0,
                            ..default()
                        },
                        label(&atlas, "", 21.0, GOLD),
                    ));
                    for stat in Stat::ALL {
                        list.spawn((
                            Line::Value(stat),
                            Node {
                                margin: px(4).top(),
                                flex_shrink: 0.0,
                                ..default()
                            },
                            label(&atlas, "", 21.0, TEXT),
                        ));
                        list.spawn((
                            Line::Sources(stat),
                            Node {
                                flex_shrink: 0.0,
                                ..default()
                            },
                            label(&atlas, "", 18.0, MUTED),
                        ));
                    }
                });
        });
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
    let (inventory, sheet, statuses, riding, gold) = player.into_inner();
    // Expiration runs without marking Statuses changed, even online.
    let active = || statuses.iter().map(|s| (s.def.name, s.level()));
    if !window.is_changed()
        && !inventory.is_changed()
        && !sheet.is_changed()
        && !gold.is_changed()
        && last.iter().copied().eq(active())
    {
        return;
    }
    last.clear();
    last.extend(active());
    for (line, mut text) in &mut lines {
        let value = match *line {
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
