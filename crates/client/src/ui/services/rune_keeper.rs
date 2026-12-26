//! The window of who changes runes: the old one, which is destroyed, the
//! weapon, the new one from the bag, the spells before and after, and the
//! button to keep pressed.

use bevy::prelude::*;

use super::{
    hold::hold_button,
    shell::{self, Asker, Seen},
};
use crate::{
    actors::player::PlayerCommand,
    gold::Ledger,
    items::{
        catalog::{NpcService, Rune, Slot},
        inventory::{Inventory, Item, Place},
        rune_replacement::{replace_rune, rune_change_price},
    },
    render::atlas::{Atlas, Sheet, item_icon, rune_color, rune_icon},
    ui::{
        EDGE, GOLD, MUTED, RED, SLOT, TEXT, button, inventory::InventoryWindow, label,
        runic::rune_name, scroll,
    },
};

const WIDTH: f32 = 520.0;

/// The weapon and the new rune that the player picked.
#[derive(Resource, Default)]
pub(super) struct KeeperChoice {
    weapon: Option<Place>,
    rune: Option<Rune>,
}

#[derive(Component)]
pub(super) struct Keeper;

/// Runic weapons that already have a rune, the one in hand first.
fn weapons(inventory: &Inventory) -> Vec<(Place, Item)> {
    let mut found: Vec<_> = inventory
        .items()
        .filter(|(place, item)| !place.is_in_vault() && item.id.is_runic() && item.rune.is_some())
        .collect();
    found.sort_by_key(|(place, _)| *place != Place::Equipped(Slot::Weapon));
    found
}

/// The kinds of rune in the bag, each with the place of one.
fn offered(inventory: &Inventory) -> Vec<(Rune, Place)> {
    Rune::ALL
        .into_iter()
        .filter_map(|rune| {
            let (place, _) = inventory
                .items()
                .find(|(place, item)| matches!(place, Place::Bag(_)) && item.id == rune.item())?;
            Some((rune, place))
        })
        .collect()
}

pub(super) fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    bag: Res<InventoryWindow>,
    choice: Res<KeeperChoice>,
    player: Asker,
    mut last: Local<Seen>,
    drawn: Query<Entity, With<Keeper>>,
) {
    let (inventory, gold, crafter, is_fighting, is_riding) = player.into_inner();
    let wanted = shell::seen(
        crafter.filter(|_| !bag.is_open),
        |service| service == NpcService::ChangesRunes,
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
    let weapons = weapons(&inventory);
    let weapon = weapons
        .iter()
        .find(|(place, _)| Some(*place) == choice.weapon)
        .or(weapons.first())
        .copied();
    let runes = offered(&inventory);
    let new = runes
        .iter()
        .find(|(rune, _)| Some(*rune) == choice.rune)
        .or_else(|| {
            // One that changes something, if there is one.
            let old = weapon.and_then(|(_, item)| item.active_rune());
            runes.iter().find(|(rune, _)| Some(*rune) != old)
        })
        .or(runes.first())
        .copied();
    shell::window(&mut commands, &atlas, Keeper, npc, WIDTH, |panel| {
        let Some((place, item)) = weapon else {
            let line = "Non hai armi con una runa. La prima si mette da soli, dalla borsa.";
            panel.spawn(label(&atlas, line, 20.0, MUTED));
            return;
        };
        choose_weapon(panel, &atlas, &weapons, place);
        exchange(panel, &atlas, item, &runes, new.map(|(rune, _)| rune));
        let Some((rune, from)) = new else {
            let line = "Non hai rune nella borsa: le vende Agata";
            panel.spawn(label(&atlas, line, 20.0, MUTED));
            return;
        };
        spells(panel, &atlas, item, rune);
        let price = rune_change_price(item.def().tier.unwrap_or(1));
        // The rules have the last word, but what they will say is already known.
        let refusal = blocked.or_else(|| {
            let mut after = Inventory::clone(&inventory);
            let mut left = *gold;
            replace_rune(&mut after, &mut left, place, from, &mut Ledger::default()).err()
        });
        panel.spawn(label(
            &atlas,
            "La runa nuova: quella nella borsa",
            18.0,
            MUTED,
        ));
        shell::amount(panel, &atlas, "Selce", price, GOLD);
        shell::amount(panel, &atlas, "Totale", price, GOLD);
        shell::news(panel, &atlas, *gold, refusal);
        let order = refusal.is_none().then_some(PlayerCommand::ReplaceRune {
            weapon: place,
            rune: from,
        });
        hold_button(panel, &atlas, "Tieni premuto per sostituire", order);
    });
}

/// One small button for each weapon, when there is more than one.
fn choose_weapon(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    weapons: &[(Place, Item)],
    chosen: Place,
) {
    if weapons.len() < 2 {
        return;
    }
    parent
        .spawn((
            Node {
                flex_wrap: FlexWrap::Wrap,
                column_gap: px(4),
                row_gap: px(4),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            for &(place, item) in weapons {
                let edge = if place == chosen { GOLD } else { EDGE };
                let mut square = row.spawn((
                    Node {
                        padding: px(2).all(),
                        border: px(2).all(),
                        ..default()
                    },
                    BorderColor::all(edge),
                ));
                button(&mut square, SLOT);
                square
                    .with_children(|square| {
                        shell::picture(square, atlas, Sheet::Effects, item_icon(item.id), 36.0);
                    })
                    .observe(
                        move |_: On<PointerClick>, mut choice: ResMut<KeeperChoice>| {
                            choice.weapon = Some(place);
                        },
                    );
            }
        });
}

/// The old rune, the weapon and the new rune, from left to right.
fn exchange(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    weapon: Item,
    runes: &[(Rune, Place)],
    new: Option<Rune>,
) {
    parent
        .spawn((
            Node {
                justify_content: JustifyContent::SpaceBetween,
                align_items: AlignItems::Center,
                column_gap: px(10),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|row| {
            row.spawn(column()).with_children(|old| {
                let Some(rune) = weapon.rune else {
                    return;
                };
                shell::picture(old, atlas, Sheet::Runes, rune_icon(rune), 54.0);
                let name = if weapon.rune_broken {
                    format!("{} distrutta", rune_name(rune))
                } else {
                    rune_name(rune).to_owned()
                };
                old.spawn(label(atlas, name, 20.0, rune_color(rune)));
                old.spawn(label(atlas, "Si distrugge", 20.0, RED.lighter(0.15)));
            });
            row.spawn(column()).with_children(|middle| {
                // The weapon on the sigil of the new rune: how it will be.
                if let Some(rune) = new {
                    shell::picture(middle, atlas, Sheet::Runes, rune_icon(rune), 72.0);
                }
                shell::picture(middle, atlas, Sheet::Effects, item_icon(weapon.id), 54.0);
                middle.spawn(label(atlas, weapon.def().name, 18.0, TEXT));
            });
            row.spawn(column()).with_children(|choices| {
                choices.spawn(label(atlas, "Runa nuova", 18.0, MUTED));
                for &(rune, _) in runes {
                    let edge = if Some(rune) == new { GOLD } else { EDGE };
                    let mut entry = choices.spawn((
                        Node {
                            align_items: AlignItems::Center,
                            column_gap: px(6),
                            padding: px(2).all(),
                            border: px(2).all(),
                            ..default()
                        },
                        BorderColor::all(edge),
                    ));
                    button(&mut entry, SLOT);
                    entry
                        .with_children(|entry| {
                            shell::picture(entry, atlas, Sheet::Runes, rune_icon(rune), 36.0);
                            entry.spawn(label(atlas, rune_name(rune), 20.0, rune_color(rune)));
                        })
                        .observe(
                            move |_: On<PointerClick>, mut choice: ResMut<KeeperChoice>| {
                                choice.rune = Some(rune);
                            },
                        );
                }
            });
        });
}

fn column() -> impl Bundle {
    (
        Node {
            flex_grow: 1.0,
            flex_basis: px(0),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: px(4),
            ..default()
        },
        Pickable::IGNORE,
    )
}

/// The three spells as they are now and as they will be.
fn spells(parent: &mut ChildSpawnerCommands, atlas: &Atlas, weapon: Item, new: Rune) {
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
                let before = spell.runic_def(weapon.active_rune());
                let after = spell.runic_def(Some(new));
                list.spawn(label(atlas, after.name, 20.0, GOLD));
                let line = format!("Prima: {}", before.describe());
                list.spawn(label(atlas, line, 17.0, MUTED));
                let line = format!("Dopo: {}", after.describe());
                list.spawn(label(atlas, line, 17.0, TEXT));
            }
        });
}
