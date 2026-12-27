//! The window of who repairs: what is worn out, and for the chosen item the
//! price, the fee, the total and what becomes of the rune.

use bevy::prelude::*;

use super::shell::{self, Asker, Seen};
use crate::{
    actors::player::PlayerCommand,
    gold::Ledger,
    items::{
        catalog::{NpcService, Slot},
        durability,
        inventory::{Inventory, Item, Place},
        repair::repair,
        repair_quote::RepairQuote,
    },
    render::atlas::{Atlas, Sheet, item_icon},
    ui::{
        EDGE, GOLD, GREEN, MUTED, RED, SLOT, TEXT, button, durability_bar::durability_color,
        inventory::InventoryWindow, label, runic::rune_name, scroll,
    },
};

const WIDTH: f32 = 420.0;

/// The item that the player picked.
#[derive(Resource, Default)]
pub(super) struct RepairChoice(Option<Place>);

#[derive(Component)]
pub(super) struct Workbench;

/// What is worn or carried and can be repaired, what is worn first.
fn worn_out(inventory: &Inventory, fee: u32) -> Vec<(Place, Item, RepairQuote)> {
    let mut found: Vec<_> = inventory
        .items()
        .filter(|(place, _)| !place.is_in_vault())
        .filter_map(|(place, item)| Some((place, item, RepairQuote::of(&item, fee)?)))
        .collect();
    found.sort_by_key(|(place, ..)| {
        !matches!(
            place,
            Place::Equipped(Slot::Weapon | Slot::Helmet | Slot::Armor | Slot::Shoes)
        )
    });
    found
}

pub(super) fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    bag: Res<InventoryWindow>,
    choice: Res<RepairChoice>,
    player: Asker,
    mut last: Local<Seen>,
    drawn: Query<Entity, With<Workbench>>,
) {
    let (inventory, gold, crafter, is_fighting, is_riding) = player.into_inner();
    let wanted = shell::seen(
        crafter.filter(|_| !bag.is_open),
        |service| matches!(service, NpcService::Repairs { .. }),
        is_fighting,
        is_riding,
    );
    let is_stale = inventory.is_changed() || gold.is_changed() || choice.is_changed();
    if *last == wanted && (wanted.is_none() || !is_stale) {
        return;
    }
    *last = wanted;
    for entity in &drawn {
        commands.entity(entity).despawn();
    }
    let Some((npc, blocked)) = wanted else {
        return;
    };
    let Some(NpcService::Repairs { fee }) = npc.def().service else {
        return;
    };
    let items = worn_out(&inventory, fee);
    let chosen = items
        .iter()
        .find(|(place, ..)| Some(*place) == choice.0)
        .or(items.first())
        .copied();
    shell::window(&mut commands, &atlas, Workbench, npc, WIDTH, |panel| {
        let Some((place, item, quote)) = chosen else {
            panel.spawn(label(&atlas, "Non hai niente da riparare", 20.0, MUTED));
            return;
        };
        list(panel, &atlas, &items, place);
        condition(panel, &atlas, item);
        shell::amount(panel, &atlas, "Prezzo", quote.price, TEXT);
        shell::amount(panel, &atlas, &format!("Fee {fee}%"), quote.fee, TEXT);
        shell::amount(panel, &atlas, "Totale", quote.total(), GOLD);
        // The rules have the last word, but what they will say is already known.
        let refusal = blocked.or_else(|| {
            let mut after = Inventory::clone(&inventory);
            let mut left = *gold;
            repair(&mut after, &mut left, place, fee, &mut Ledger::default()).err()
        });
        shell::news(panel, &atlas, *gold, refusal);
        let order = refusal.is_none().then_some(PlayerCommand::Repair {
            place,
            item: item.id,
        });
        shell::ask_button(panel, &atlas, "Ripara", order);
    });
}

fn list(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    items: &[(Place, Item, RepairQuote)],
    chosen: Place,
) {
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(3),
                min_height: px(0),
                flex_shrink: 1.0,
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .observe(scroll)
        .with_children(|list| {
            for &(place, item, _) in items {
                let edge = if place == chosen { GOLD } else { EDGE };
                let mut entry = list.spawn((
                    Node {
                        flex_shrink: 0.0,
                        align_items: AlignItems::Center,
                        column_gap: px(8),
                        padding: px(2).all(),
                        border: px(2).all(),
                        ..default()
                    },
                    BorderColor::all(edge),
                ));
                button(&mut entry, SLOT);
                entry
                    .with_children(|entry| {
                        shell::picture(entry, atlas, Sheet::Effects, item_icon(item.id), 36.0);
                        entry.spawn((
                            Node {
                                flex_grow: 1.0,
                                ..default()
                            },
                            label(atlas, item.def().name, 20.0, TEXT),
                        ));
                        let worn = durability::percent(item.durability);
                        let color = durability_color(item.durability);
                        entry.spawn(label(atlas, worn, 18.0, color));
                    })
                    .observe(
                        move |_: On<PointerClick>, mut choice: ResMut<RepairChoice>| {
                            choice.0 = Some(place);
                        },
                    );
            }
        });
}

/// Where the item goes back to, and whether its rune is still good.
fn condition(parent: &mut ChildSpawnerCommands, atlas: &Atlas, item: Item) {
    let from = durability::percent(item.durability);
    let line = format!("{}: da {from} a 100%", item.def().name);
    parent.spawn(label(atlas, line, 18.0, TEXT));
    let Some(rune) = item.rune else {
        return;
    };
    let (line, color) = if item.rune_broken {
        let line = "Runa distrutta: la riparazione non la riporta indietro";
        (line.to_owned(), RED.lighter(0.15))
    } else {
        let line = format!("Runa {} salva", rune_name(rune));
        (line, GREEN.lighter(0.15))
    };
    parent.spawn(label(atlas, line, 18.0, color));
}
