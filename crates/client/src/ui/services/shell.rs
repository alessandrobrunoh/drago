//! What the windows of the services have in common: who is asking, the frame
//! with the name of who answers, a line of Gold and the button that asks.

use bevy::prelude::*;

use crate::{
    actors::player::PlayerCommand,
    combat::fight::InCombat,
    gold::Gold,
    items::{
        catalog::{NpcId, NpcService},
        crafting::AtCrafter,
        inventory::Inventory,
        service_refusal::ServiceRefusal,
    },
    mounts::Riding,
    online::LocalPlayer,
    render::atlas::{Atlas, Frame, Sheet},
    state::AppState,
    ui::{
        GOLD, MUTED, RED, SLOT, TEXT, button, button_frame, gold_text, label, panel, text_button,
        window_place,
    },
};

/// In a taller screen the windows do not grow any more.
const HEIGHT: f32 = 640.0;

pub(super) type Asker<'w, 's> = Single<
    'w,
    's,
    (
        Ref<'static, Inventory>,
        Ref<'static, Gold>,
        Option<&'static AtCrafter>,
        Has<InCombat>,
        Has<Riding>,
    ),
    With<LocalPlayer>,
>;

/// Which window is drawn, and what keeps the player from using it.
pub(super) type Seen = Option<(NpcId, Option<ServiceRefusal>)>;

/// The window to draw, if the player talks with who offers this service.
pub(super) fn seen(
    crafter: Option<&AtCrafter>,
    is_wanted: fn(NpcService) -> bool,
    is_fighting: bool,
    is_riding: bool,
) -> Seen {
    let npc = crafter?.0;
    npc.def().service.filter(|service| is_wanted(*service))?;
    let blocked = if is_fighting {
        Some(ServiceRefusal::Fighting)
    } else if is_riding {
        Some(ServiceRefusal::Mounted)
    } else {
        None
    };
    Some((npc, blocked))
}

/// The frame of a window, with the name of who answers and the button that
/// closes it.
pub(super) fn window(
    commands: &mut Commands,
    atlas: &Atlas,
    marker: impl Component,
    npc: NpcId,
    width: f32,
    body: impl FnOnce(&mut ChildSpawnerCommands),
) {
    let def = npc.def();
    commands
        .spawn((
            marker,
            window_place(),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|place| {
            place
                .spawn(panel(Node {
                    width: px(width),
                    max_height: px(HEIGHT),
                    ..default()
                }))
                .with_children(|panel| {
                    panel
                        .spawn((
                            Node {
                                align_items: AlignItems::Center,
                                column_gap: px(14),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|header| {
                            header.spawn(label(atlas, def.name, 30.0, GOLD));
                            header.spawn((
                                Node {
                                    flex_grow: 1.0,
                                    ..default()
                                },
                                label(atlas, def.trade, 22.0, TEXT),
                            ));
                            text_button(header, atlas, "X", SLOT).observe(
                                |_: On<PointerClick>, mut orders: MessageWriter<PlayerCommand>| {
                                    orders.write(PlayerCommand::CloseCrafter);
                                },
                            );
                        });
                    body(panel);
                });
        });
}

/// A picture of the atlas in a square.
pub(super) fn picture(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    sheet: Sheet,
    frame: &Frame,
    side: f32,
) {
    parent.spawn((
        Node {
            width: px(side),
            height: px(side),
            flex_shrink: 0.0,
            ..default()
        },
        atlas.picture(sheet, frame),
        Pickable::IGNORE,
    ));
}

/// "Fee    11 Gold", one amount on each row.
pub(super) fn amount(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    name: &str,
    gold: u64,
    color: Color,
) {
    parent
        .spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(20),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn(label(atlas, name, 20.0, MUTED));
            row.spawn(label(atlas, gold_text(gold), 20.0, color));
        });
}

/// What the player has, and why the button below does nothing.
pub(super) fn news(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    gold: Gold,
    refusal: Option<ServiceRefusal>,
) {
    let owned = format!("ne hai {}", gold_text(gold.0));
    parent.spawn(label(atlas, owned, 18.0, MUTED));
    if let Some(refusal) = refusal {
        parent.spawn(label(atlas, refusal.message(), 20.0, RED.lighter(0.15)));
    }
}

/// A button that asks the server on a click, grey when it would refuse.
pub(super) fn ask_button(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    verb: &str,
    order: Option<PlayerCommand>,
) {
    let (color, ink) = if order.is_some() {
        (RED, TEXT)
    } else {
        (SLOT, MUTED)
    };
    let mut frame = parent.spawn(button_frame(color));
    frame.with_child(label(atlas, verb, 28.0, ink));
    let Some(order) = order else {
        return;
    };
    button(&mut frame, color);
    frame.observe(
        move |click: On<PointerClick>, mut orders: MessageWriter<PlayerCommand>| {
            if click.button == PointerButton::Primary {
                orders.write(order);
            }
        },
    );
}
