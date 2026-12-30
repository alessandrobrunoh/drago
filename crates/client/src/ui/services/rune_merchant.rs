//! The window of who sells runes: the four of them in large, what each would
//! do with the weapon in hand, and the price.

use bevy::prelude::*;

use super::shell::{self, Asker, Seen};
use crate::{
    actors::player::PlayerCommand,
    config::RUNE_PRICE,
    gold::Ledger,
    items::{
        catalog::{NpcService, Rune},
        inventory::Inventory,
        rune_purchase::buy_rune,
    },
    render::atlas::{Atlas, Sheet, rune_color, rune_icon},
    ui::{
        EDGE, GOLD, MUTED, SLOT, TEXT, button, inventory::InventoryWindow, label, runic::rune_name,
        scroll,
    },
};

const WIDTH: f32 = 500.0;

/// The rune that the player is looking at.
#[derive(Resource)]
pub(super) struct RuneShelf {
    chosen: Rune,
}

impl Default for RuneShelf {
    fn default() -> Self {
        Self { chosen: Rune::Fire }
    }
}

#[derive(Component)]
pub(super) struct Shelf;

/// What a rune makes of a weapon.
fn role(rune: Rune) -> &'static str {
    match rune {
        Rune::Fire => "Danno",
        Rune::Stone => "Tank",
        Rune::Holy => "Cura",
        Rune::Arcane => "Support",
    }
}

pub(super) fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    bag: Res<InventoryWindow>,
    shelf: Res<RuneShelf>,
    player: Asker,
    mut last: Local<Seen>,
    drawn: Query<Entity, With<Shelf>>,
) {
    let (inventory, gold, crafter, is_fighting, is_riding) = player.into_inner();
    let wanted = shell::seen(
        crafter.filter(|_| !bag.is_open),
        |service| service == NpcService::SellsRunes,
        is_fighting,
        is_riding,
    );
    let is_stale = inventory.is_changed() || gold.is_changed() || shelf.is_changed();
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
    let chosen = shelf.chosen;
    // The rules have the last word, but what they will say is already known.
    let refusal = blocked.or_else(|| {
        let mut after = Inventory::clone(&inventory);
        let mut left = *gold;
        buy_rune(&mut after, &mut left, chosen, &mut Ledger::default()).err()
    });
    shell::window(&mut commands, &atlas, Shelf, npc, WIDTH, |panel| {
        runes(panel, &atlas, chosen);
        spells(panel, &atlas, &inventory, chosen);
        shell::amount(panel, &atlas, "Prezzo", RUNE_PRICE, GOLD);
        let owned = format!("Nella borsa: {}", inventory.count(chosen.item()));
        panel.spawn(label(&atlas, owned, 18.0, MUTED));
        shell::news(panel, &atlas, *gold, refusal);
        let order = refusal.is_none().then_some(PlayerCommand::BuyRune(chosen));
        shell::ask_button(panel, &atlas, "Compra", order);
    });
}

fn runes(parent: &mut ChildSpawnerCommands, atlas: &Atlas, chosen: Rune) {
    parent
        .spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                column_gap: px(8),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            for rune in Rune::ALL {
                let edge = if rune == chosen { GOLD } else { EDGE };
                let mut card = row.spawn((
                    Node {
                        flex_grow: 1.0,
                        flex_basis: px(0),
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        padding: px(6).all(),
                        border: px(2).all(),
                        ..default()
                    },
                    BorderColor::all(edge),
                ));
                button(&mut card, SLOT);
                card.with_children(|card| {
                    shell::picture(card, atlas, Sheet::Runes, rune_icon(rune), 72.0);
                    card.spawn(label(atlas, rune_name(rune), 22.0, rune_color(rune)));
                    card.spawn(label(atlas, role(rune), 18.0, TEXT));
                })
                .observe(
                    move |_: On<PointerClick>, mut shelf: ResMut<RuneShelf>| shelf.chosen = rune,
                );
            }
        });
}

/// What the three spells of the weapon in hand would do with this rune.
fn spells(parent: &mut ChildSpawnerCommands, atlas: &Atlas, inventory: &Inventory, rune: Rune) {
    let Some(weapon) = inventory.weapon_item().filter(|item| item.id.is_runic()) else {
        let line = "Impugna un'arma runica per vedere che cosa cambia";
        parent.spawn(label(atlas, line, 18.0, MUTED));
        return;
    };
    let title = format!("Con la tua {}", weapon.def().name);
    parent.spawn(label(atlas, title, 20.0, TEXT));
    parent
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: px(4),
                min_height: px(0),
                flex_shrink: 1.0,
                overflow: Overflow::scroll_y(),
                ..default()
            },
            ScrollPosition::default(),
        ))
        .observe(scroll)
        .with_children(|list| {
            for spell in weapon.spells() {
                let def = spell.runic_def(Some(rune));
                list.spawn(label(atlas, def.name, 20.0, GOLD));
                list.spawn(label(atlas, def.describe(), 17.0, TEXT));
            }
        });
}
