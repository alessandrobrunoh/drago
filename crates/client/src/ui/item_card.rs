//! An item and its choices, independent of where the item is kept.

use bevy::prelude::*;

use super::{
    BUFF, DEBUFF, EDGE, GOLD, INK, MUTED, RED, SLOT, TEXT, durability_bar::durability_color, label,
    panel, rarity_color::rarity_color,
};
use crate::{
    combat::{spells::SpellId, stats::Stat},
    config::TOOL_FACTORS,
    items::{
        catalog::{ItemDef, ItemId, Rune, Slot, Source},
        durability,
        inventory::{Item, SpellKey},
    },
    keys::{Action, KeyText},
    render::atlas::{Atlas, Sheet, rune_color, rune_icon, spell_icon},
};

pub(super) fn tier_color(tier: u8) -> Color {
    match tier {
        2 => BUFF,
        3 => DEBUFF,
        _ => TEXT,
    }
}

/// The button of a spell to choose.
#[derive(Component)]
pub struct SpellButton(pub SpellId);

/// Texts about the spell under the pointer.
#[derive(Clone, Copy)]
struct Preview {
    title: Entity,
    text: Entity,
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
            if let Some(rune) = item.rune.or_else(|| Rune::from_item(item.id)) {
                card.spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(8),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![
                        (
                            Node {
                                width: px(34),
                                height: px(34),
                                ..default()
                            },
                            atlas.picture(Sheet::Runes, rune_icon(rune)),
                            Pickable::IGNORE,
                        ),
                        label(atlas, rune_name(rune), 19.0, rune_color(rune))
                    ],
                ));
            }
            let kind = def.slot.map_or("Materiale", Slot::name);
            if let Some(tier) = def.tier {
                let title = format!("Tier {tier}   {kind}");
                card.spawn(label(atlas, title, 20.0, tier_color(tier)));
            } else {
                card.spawn(label(atlas, kind, 20.0, TEXT));
            }
            if item.has_rarity() {
                let rarity = item.rarity.name();
                card.spawn(label(atlas, rarity, 20.0, rarity_color(item.rarity)));
            }
            if item.has_wear() {
                let line = format!("Durabilità {}", durability::percent(item.durability));
                card.spawn(label(atlas, line, 18.0, durability_color(item.durability)));
            }
            if item.rune_broken {
                card.spawn(label(atlas, "Runa distrutta", 18.0, RED));
            }
            if item.is_spent() {
                let line = "Inutilizzabile: va riparata";
                card.spawn(label(atlas, line, 18.0, RED));
            }
            if let Some(line) = tool_line(def).or_else(|| origin_line(def)) {
                card.spawn(label(atlas, line, 18.0, TEXT));
            }
            if let Some(line) = needed_tool(def) {
                card.spawn(label(atlas, line, 18.0, TEXT));
            }
            if let Some(attack) = item.attack() {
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
            if let Some(signature) = item.created_by {
                let author = match signature.name() {
                    // Who plays alone has no name.
                    "" => "te",
                    name => name,
                };
                card.spawn(label(atlas, format!("Creato da {author}"), 18.0, MUTED));
            }
            if def.bound {
                let line = "Resta con te finché non la sostituisci";
                card.spawn(label(atlas, line, 18.0, MUTED));
            } else if !def.tradable {
                card.spawn(label(atlas, "Non si può vendere", 18.0, MUTED));
            }
            // Tools, materials and the animals that only run have no spells.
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
            // A broken rune gives the effects of no rune.
            let rune = item.active_rune();
            let first_def = if first.is_runic() {
                first.runic_def(rune)
            } else {
                first.def()
            };
            let title = card.spawn(label(atlas, first_def.name, 21.0, GOLD)).id();
            let text = card
                .spawn((
                    Node {
                        height: px(176),
                        ..default()
                    },
                    label(atlas, first_def.describe(), 17.0, TEXT),
                ))
                .id();
            let preview = Preview { title, text };
            card.commands().entity(groups).with_children(|groups| {
                // The animals that fight take the keys of the weapon.
                let place = match def.slot {
                    Some(Slot::Mount) => Some(Slot::Weapon),
                    slot => slot,
                };
                for key in SpellKey::ALL {
                    let (slot, group) = key.source();
                    if Some(slot) != place {
                        continue;
                    }
                    groups
                        .spawn(Node {
                            align_items: AlignItems::Center,
                            column_gap: px(4),
                            ..default()
                        })
                        .with_children(|row| {
                            row.spawn((
                                KeyText::of(Action::Spell(key)),
                                label(atlas, key.label(), 21.0, GOLD),
                            ));
                            for &spell in def.spells[group] {
                                let chosen = item.spell(group) == Some(spell);
                                spell_button(
                                    row, atlas, spell, rune, chosen, preview, on_spell,
                                );
                            }
                        });
                }
            });
        });
}

fn rune_name(rune: Rune) -> &'static str {
    match rune {
        Rune::Fire => "Fire",
        Rune::Stone => "Pietra",
        Rune::Holy => "Holy",
    }
}

/// What a tool gathers, up to which tier, and how much sooner.
fn tool_line(def: &ItemDef) -> Option<String> {
    let (source, tier) = (def.gathers?, def.tier?);
    let material = match source {
        Source::Wood => "legno",
        Source::Stone => "pietra",
        Source::Ore => "metallo",
    };
    let best = ItemId::ALL
        .into_iter()
        .map(ItemId::def)
        .filter(|other| other.source == Some(source))
        .filter(|other| other.needs_tool.is_none_or(|needed| needed <= tier))
        .filter_map(|other| other.tier)
        .max()?;
    let factor = TOOL_FACTORS[usize::from(tier) - 1];
    let saved = (1.0 - factor) * 100.0;
    Some(format!(
        "Raccoglie {material} fino al tier {best}: {saved:.0}% di tempo in meno"
    ))
}

/// Which tool a material asks for, if bare hands are not enough.
pub fn needed_tool(def: &ItemDef) -> Option<&'static str> {
    // The build accepts only a tier below the one of the material: 1 or 2.
    let is_first = def.needs_tool? == 1;
    Some(match (def.source?, is_first) {
        (Source::Wood, true) => "Serve un'ascia di tier 1 o superiore",
        (Source::Wood, false) => "Serve un'ascia di tier 2 o superiore",
        (Source::Stone, true) => "Serve un mazzuolo di tier 1 o superiore",
        (Source::Stone, false) => "Serve un mazzuolo di tier 2 o superiore",
        (Source::Ore, true) => "Serve un piccone di tier 1 o superiore",
        (Source::Ore, false) => "Serve un piccone di tier 2 o superiore",
    })
}

/// Where a material is found.
fn origin_line(def: &ItemDef) -> Option<String> {
    if !def.stacks() {
        return None;
    }
    let Some(source) = def.source else {
        return Some("Si trova solo nella cassa del drago".to_owned());
    };
    let origin = match source {
        Source::Wood => "dagli alberi",
        Source::Stone => "dai massi",
        Source::Ore => "dai massi con una vena",
    };
    // As `Zone::tier` says. In the wood there are no rocks.
    let zone = match (def.tier, source) {
        (Some(1), _) => "nei Prati di Brina",
        (Some(2), Source::Wood) => "nel Bosco Antico e nelle Alture Spezzate",
        (Some(2), _) => "nelle Alture Spezzate",
        _ => "nella Terra Bruciata",
    };
    Some(format!("Si raccoglie {origin} {zone}"))
}

fn bonuses(item: Item) -> String {
    let mut parts = Vec::new();
    for stat in Stat::ALL {
        let value = stat.of(&item.stats());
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
    rune: Option<Rune>,
    chosen: bool,
    preview: Preview,
    on_spell: Option<OnSpell>,
) {
    // Up to six in a row: the name is in the preview.
    let mut button = row.spawn((
        SpellButton(spell),
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            width: px(46),
            height: px(46),
            border: px(2).all(),
            ..default()
        },
        BackgroundColor(if chosen { SLOT } else { INK }),
        BorderColor::all(if chosen { GOLD } else { EDGE }),
        children![(
            Node {
                width: px(36),
                height: px(36),
                ..default()
            },
            atlas.picture(Sheet::Effects, spell_icon(spell)),
            Pickable::IGNORE,
        )],
    ));
    button.observe(move |_: On<PointerOver>, mut texts: Query<&mut Text>| {
        let def = if spell.is_runic() {
            spell.runic_def(rune)
        } else {
            spell.def()
        };
        for (entity, shown) in [
            (preview.title, def.name.to_owned()),
            (preview.text, def.describe()),
        ] {
            if let Ok(mut text) = texts.get_mut(entity) {
                text.0 = shown;
            }
        }
    });
    if let Some(attach) = on_spell {
        attach(&mut button, spell);
    }
}
