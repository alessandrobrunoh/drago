//! The window of a sack: what the fallen left, beside the inventory. One can only
//! take, and what somebody else takes goes away from here too.

use bevy::prelude::*;

use super::{
    container::{ROWS, SlotList},
    hands::{Hands, drop_outside, is_modified, paint_on_out, paint_on_over, spawn_ghost},
    view::{GAP, SLOT_SIZE, View, draw_item, grid},
};
use crate::{
    actors::player::PlayerCommand,
    input::FULL_BAG,
    items::sack::{AtSack, Kept, Taking},
    online::LocalPlayer,
    render::{
        atlas::{Atlas, Sheet},
        frames,
    },
    ui::{
        EDGE, GOLD, MUTED, RED, SLOT, TEXT, gold_text, label, panel, scroll, set_text,
        style::Surface, text_button,
    },
};

/// Seconds at the end in which the time is red.
const LAST_SECONDS: f32 = 30.0;

/// Square with something of the open sack, by its number.
#[derive(Component, Clone, Copy)]
pub struct SackSlot(pub u32);

/// The time left before everything disappears.
#[derive(Component)]
pub(super) struct Countdown;

/// "Sacchetta di Luca", also when the name has an article.
pub fn title(name: &str) -> String {
    if name.is_empty() {
        // Who plays alone has no name.
        "La tua sacchetta".to_owned()
    } else if let Some(name) = name.strip_prefix("Il ") {
        format!("Sacchetta del {name}")
    } else if let Some(name) = name.strip_prefix("La ") {
        format!("Sacchetta della {name}")
    } else {
        format!("Sacchetta di {name}")
    }
}

fn time_left(sack: &AtSack) -> (String, Color) {
    let seconds = sack.left.ceil() as u32;
    let text = format!("Sparisce tra {}:{:02}", seconds / 60, seconds % 60);
    let color = if sack.left <= LAST_SECONDS {
        RED.lighter(0.15)
    } else {
        TEXT
    };
    (text, color)
}

impl View<'_> {
    pub(super) fn sack(
        &self,
        parent: &mut ChildSpawnerCommands,
        sack: &AtSack,
        at: ScrollPosition,
    ) {
        parent.spawn(panel(Node::default())).with_children(|panel| {
            self.header(panel, &title(&sack.name), None, false);
            let (text, color) = time_left(sack);
            panel.spawn((Countdown, label(self.atlas, text, 20.0, color)));
            if sack.gold > 0 {
                self.gold(panel, sack.gold);
            }
            if !sack.items.is_empty() {
                panel
                    .spawn((
                        SlotList::Sack,
                        Node {
                            max_height: px(ROWS * (SLOT_SIZE + GAP)),
                            overflow: Overflow::scroll_y(),
                            ..grid(4)
                        },
                        at,
                    ))
                    .observe(scroll)
                    .with_children(|slots| {
                        for kept in &sack.items {
                            self.kept(slots, *kept);
                        }
                    });
            }
            panel
                .spawn((
                    Node {
                        justify_content: JustifyContent::Center,
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|buttons| {
                    text_button(buttons, self.atlas, "Prendi tutto", RED).observe(take_all);
                });
            let hint = "Clic destro o Maiusc + clic: prendi";
            panel.spawn(label(self.atlas, hint, 18.0, MUTED));
        });
    }

    fn gold(&self, parent: &mut ChildSpawnerCommands, gold: u64) {
        parent
            .spawn((
                Node {
                    align_items: AlignItems::Center,
                    padding: UiRect::axes(px(10), px(4)),
                    border: px(2).all(),
                    ..default()
                },
                BackgroundColor(SLOT),
                Surface::Trim,
                BorderColor::all(EDGE),
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(36),
                        height: px(36),
                        ..default()
                    },
                    self.atlas.picture(Sheet::Effects, &frames::GOLD_ICON[0][0]),
                    Pickable::IGNORE,
                ));
                row.spawn((
                    Node {
                        flex_grow: 1.0,
                        margin: px(8).left(),
                        ..default()
                    },
                    label(self.atlas, gold_text(gold), 24.0, GOLD),
                ));
                text_button(row, self.atlas, "Prendi", RED).observe(
                    |click: On<PointerClick>, mut hands: Hands| {
                        if click.button == PointerButton::Primary {
                            hands.take(Taking::Gold);
                        }
                    },
                );
            });
    }

    fn kept(&self, parent: &mut ChildSpawnerCommands, kept: Kept) {
        let mut slot = parent.spawn((
            SackSlot(kept.number),
            Surface::Trim,
            Node {
                width: px(SLOT_SIZE),
                height: px(SLOT_SIZE),
                border: px(3).all(),
                ..default()
            },
            BackgroundColor(SLOT),
            BorderColor::all(EDGE),
        ));
        draw_item(&mut slot, self.atlas, kept.item);
        slot.observe(paint_on_over)
            .observe(paint_on_out)
            .observe(take_one)
            .observe(start_drag)
            .observe(drop_outside);
    }
}

/// With the right button, or with Shift like everywhere else to move something
/// to the other window.
fn take_one(
    click: On<PointerClick>,
    slots: Query<&SackSlot>,
    keys: Res<ButtonInput<KeyCode>>,
    mut hands: Hands,
) {
    let is_shift = keys.any_pressed([KeyCode::ShiftLeft, KeyCode::ShiftRight]);
    let is_asked = match click.button {
        PointerButton::Secondary => true,
        PointerButton::Primary => is_shift,
        PointerButton::Middle => false,
    };
    if is_asked
        && let Ok(slot) = slots.get(click.event_target())
    {
        hands.take(Taking::Item(slot.0));
    }
}

/// What does not fit stays in the sack, and the player is told.
fn take_all(click: On<PointerClick>, mut hands: Hands) {
    if click.button == PointerButton::Primary {
        hands.take(Taking::All);
    }
}

fn start_drag(
    drag: On<PointerDragStart>,
    mut commands: Commands,
    atlas: Res<Atlas>,
    slots: Query<&SackSlot>,
    sack: Single<&AtSack, With<LocalPlayer>>,
    keys: Res<ButtonInput<KeyCode>>,
) {
    if drag.button != PointerButton::Primary || is_modified(&keys) {
        return;
    }
    let number = slots.get(drag.event_target()).map(|slot| slot.0);
    let kept = sack.items.iter().find(|kept| Ok(kept.number) == number);
    if let Some(kept) = kept {
        spawn_ghost(&mut commands, &atlas, kept.item.id);
    }
}

impl Hands<'_, '_> {
    /// Asks for something of the open sack, if there is room for it.
    pub(super) fn take(&mut self, what: Taking) {
        let Some(sack) = self.sack() else {
            return;
        };
        let mut after = self.inventory().clone();
        let mut fits = |kept: &Kept| after.add(kept.item);
        let (is_useful, has_room) = match what {
            Taking::Gold => (sack.gold > 0, true),
            Taking::Item(number) => {
                let kept = sack.items.iter().find(|kept| kept.number == number);
                let has_room = kept.is_none_or(&mut fits);
                (kept.is_some() && has_room, has_room)
            }
            Taking::All => {
                let taken = sack.items.iter().filter(|&kept| fits(kept)).count();
                (sack.gold > 0 || taken > 0, taken == sack.items.len())
            }
        };
        if is_useful {
            self.order(PlayerCommand::Take(what));
        }
        if !has_room {
            self.notices.write(FULL_BAG);
        }
    }
}

/// Only the text changes with time: the rest of the window stays.
pub(super) fn count_down(
    sack: Single<&AtSack, With<LocalPlayer>>,
    mut texts: Query<(&mut Text, &mut TextColor), With<Countdown>>,
) {
    let (text, color) = time_left(&sack);
    for (mut old, mut ink) in &mut texts {
        set_text(&mut old, text.clone());
        ink.set_if_neq(TextColor(color));
    }
}
