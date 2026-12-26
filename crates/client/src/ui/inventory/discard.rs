//! The question before an item is destroyed for ever.

use bevy::prelude::*;

use super::{InventoryWindow, hands::Hands};
use crate::{
    items::{
        catalog::ItemId,
        chest::{AtChest, Chest},
        inventory::{Inventory, Item, Place},
        sack::AtSack,
        vault::AtVault,
    },
    online::LocalPlayer,
    render::atlas::Atlas,
    state::AppState,
    ui::{GOLD, INK, MUTED, RED, SLOT, label, panel, text_button},
};

/// What was dragged out of the inventory, until the player answers.
#[derive(Resource, Default, Debug)]
pub struct Discarding(pub Option<(Place, ItemId)>);

/// Covers the whole screen, so that clicks do not reach what is behind.
#[derive(Component)]
pub(super) struct Question;

pub(super) fn forget(mut discarding: ResMut<Discarding>) {
    discarding.0 = None;
}

/// Closing the inventory is a no, and there is nothing to ask when the item has
/// gone somewhere else in the meantime.
pub(super) fn ask(
    mut commands: Commands,
    atlas: Res<Atlas>,
    window: Res<InventoryWindow>,
    player: Single<(&Inventory, Has<AtChest>, Has<AtVault>, Has<AtSack>), With<LocalPlayer>>,
    mut discarding: ResMut<Discarding>,
    mut shown: Local<Option<(Place, Item)>>,
    drawn: Query<Entity, With<Question>>,
) {
    let (inventory, is_at_chest, is_at_vault, is_at_sack) = *player;
    let is_open = window.is_open || is_at_chest || is_at_vault || is_at_sack;
    let wanted = discarding.0.filter(|_| is_open).and_then(|(place, id)| {
        let item = inventory.get(place, &Chest::default())?;
        (item.id == id).then_some((place, item))
    });
    if wanted.is_none() && discarding.0.is_some() {
        discarding.0 = None;
    }
    if *shown == wanted {
        return;
    }
    *shown = wanted;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    if let Some((_, item)) = wanted {
        spawn(&mut commands, &atlas, item);
    }
}

fn spawn(commands: &mut Commands, atlas: &Atlas, item: Item) {
    let name = item.def().name;
    let question = match item.count {
        1 => format!("Vuoi distruggere {name}?"),
        count => format!("Vuoi distruggere {name} ({count} pezzi)?"),
    };
    commands
        .spawn((
            Question,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.5)),
            // Over the statistics, under the settings.
            GlobalZIndex(15),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|screen| {
            screen
                .spawn(panel(Node {
                    align_items: AlignItems::Center,
                    max_width: percent(90),
                    ..default()
                }))
                .with_children(|panel| {
                    panel.spawn(label(atlas, question, 28.0, GOLD));
                    panel.spawn(label(atlas, "Non si può più riavere", 20.0, MUTED));
                    panel
                        .spawn((
                            Node {
                                column_gap: px(20),
                                margin: px(6).top(),
                                ..default()
                            },
                            Pickable::IGNORE,
                        ))
                        .with_children(|answers| {
                            text_button(answers, atlas, "Sì", RED)
                                .observe(|_: On<PointerClick>, mut hands: Hands| hands.discard());
                            text_button(answers, atlas, "No", SLOT).observe(
                                |_: On<PointerClick>, mut discarding: ResMut<Discarding>| {
                                    discarding.0 = None;
                                },
                            );
                        });
                });
        });
}
