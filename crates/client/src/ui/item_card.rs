//! An item and its choices, independent of where the item is kept.

use bevy::prelude::*;

use super::{BUFF, DEBUFF, EDGE, GOLD, INK, MUTED, SLOT, TEXT, label, panel};
use crate::{
    combat::{spells::SpellId, stats::Stat},
    items::{
        catalog::Slot,
        inventory::{Item, SpellKey},
    },
    render::atlas::{Atlas, Sheet, spell_icon},
};

pub(super) fn tier_color(tier: u8) -> Color {
    match tier {
        2 => BUFF,
        3 => DEBUFF,
        _ => TEXT,
    }
}

/// Attaches the caller's click observer to a spell. Read-only cards omit it.
pub type OnSpell<'a> = &'a dyn Fn(&mut EntityCommands, SpellId);

pub fn draw(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    item: Item,
    on_spell: Option<OnSpell>,
) {
    let def = item.def();
    parent
        .spawn(panel(Node {
            width: px(348),
            ..default()
        }))
        .with_children(|card| {
            card.spawn(label(atlas, def.name, 28.0, GOLD));
            if let Some(tier) = def.tier {
                let title = format!("Tier {tier}   {}", def.slot.name());
                card.spawn(label(atlas, title, 20.0, tier_color(tier)));
            } else {
                card.spawn(label(atlas, def.slot.name(), 20.0, TEXT));
            }
            if let Some(attack) = def.attack {
                let attack = format!("Attacco automatico: {}", attack.describe());
                card.spawn(label(atlas, attack, 18.0, TEXT));
            }
            let bonuses = bonuses(item);
            if !bonuses.is_empty() {
                card.spawn(label(atlas, bonuses, 18.0, TEXT));
            }
            if let Some(mount) = def.mount {
                let text = format!(
                    "+{:.0}% velocità in sella   {:.0} vita   arriva in {:.0} secondi",
                    mount.speed * 100.0,
                    mount.health,
                    mount.call
                );
                card.spawn(label(atlas, text, 18.0, TEXT));
            }
            // An animal that only runs has nothing else to show.
            let Some(first) = item.spell(0) else {
                return;
            };

            // Reserve the same space for every preview so hovering cannot move the buttons.
            let groups = card
                .spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(5),
                    ..default()
                })
                .id();
            let preview = card
                .spawn((
                    Node {
                        height: px(176),
                        ..default()
                    },
                    label(atlas, first.def().describe(), 17.0, TEXT),
                ))
                .id();
            card.commands().entity(groups).with_children(|groups| {
                // The animals that fight take the keys of the weapon.
                let place = match def.slot {
                    Slot::Mount => Slot::Weapon,
                    slot => slot,
                };
                for key in SpellKey::ALL {
                    let (slot, group) = key.source();
                    if slot != place {
                        continue;
                    }
                    groups
                        .spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: px(4),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn(label(atlas, key.label(), 21.0, GOLD));
                            for &spell in def.spells[group] {
                                let chosen = item.spell(group) == Some(spell);
                                spell_button(row, atlas, spell, chosen, preview, on_spell);
                            }
                        });
                }
            });
        });
}

fn bonuses(item: Item) -> String {
    let mut parts = Vec::new();
    for stat in Stat::ALL {
        let value = stat.of(&item.def().stats);
        if value == 0.0 {
            continue;
        }
        let amount = match stat {
            Stat::PhysicalDefence | Stat::MagicDefence => format!("+{}", stat.show(value)),
            _ => stat.show_bonus(value),
        };
        parts.push(format!("{} {amount}", stat.name()));
    }
    parts.join("   ")
}

fn spell_button(
    row: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    spell: SpellId,
    chosen: bool,
    preview: Entity,
    on_spell: Option<OnSpell>,
) {
    let color = if chosen { GOLD } else { MUTED };
    let mut button = row.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            height: px(82),
            flex_basis: px(0),
            flex_grow: 1.0,
            min_width: px(0),
            border: px(2).all(),
            ..default()
        },
        BackgroundColor(if chosen { SLOT } else { INK }),
        BorderColor::all(if chosen { GOLD } else { EDGE }),
        children![
            (
                Node {
                    width: px(36),
                    height: px(36),
                    ..default()
                },
                atlas.picture(Sheet::Effects, spell_icon(spell)),
                Pickable::IGNORE,
            ),
            (
                label(atlas, spell.def().name, 17.0, color),
                TextLayout::justify(Justify::Center),
            ),
        ],
    ));
    button.observe(move |_: On<PointerOver>, mut texts: Query<&mut Text>| {
        if let Ok(mut text) = texts.get_mut(preview) {
            text.0 = spell.def().describe();
        }
    });
    if let Some(attach) = on_spell {
        attach(&mut button, spell);
    }
}
