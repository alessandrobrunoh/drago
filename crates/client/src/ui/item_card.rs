//! An item and its choices, independent of where the item is kept.

use bevy::prelude::*;

use super::{
    BUFF, DEBUFF, EDGE, GOLD, INK, RED, SLOT, TEXT,
    durability_bar::durability_color,
    framed, label,
    rarity_color::rarity_color,
    runic::{Socket, on_seal, rune_badge, rune_name, rune_on, rune_picture, rune_role},
    statuses::time_text,
    style::{Surface, paper_text},
    weight::kg_text,
};
use crate::{
    combat::{
        spells::{SpellId, StatusId},
        stats::Stat,
    },
    config::TOOL_FACTORS,
    items::{
        catalog::{ItemDef, ItemId, Rune, Slot, Source},
        durability,
        inventory::{Item, SpellKey},
    },
    keys::{Action, KeyText},
    render::atlas::{Atlas, Sheet, item_icon, rune_color, spell_icon},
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

#[derive(Component)]
pub(super) struct DetailSpell(pub SpellKey, pub Option<Rune>);

/// Texts about the spell under the pointer.
#[derive(Clone, Copy)]
struct Preview {
    title: Entity,
    text: Entity,
}

/// The spell on show in a card, and the rune it is shown with.
#[derive(Component, Clone, Copy)]
struct Described {
    spell: SpellId,
    rune: Option<Rune>,
}

impl Preview {
    fn write(self, now: Described, texts: &mut Query<&mut Text>) {
        let def = now.spell.runic_def(now.rune);
        let title = match rune_on(now.spell, now.rune) {
            Some(rune) => format!("{} · {}", def.name, rune_name(rune)),
            None => def.name.to_owned(),
        };
        for (entity, shown) in [(self.title, title), (self.text, def.describe())] {
            if let Ok(mut text) = texts.get_mut(entity) {
                text.0 = shown;
            }
        }
    }
}

/// Shows the same spell as if the weapon had this rune.
fn rune_button(row: &mut ChildSpawnerCommands, atlas: &Atlas, rune: Rune, preview: Preview) {
    row.spawn((
        Node {
            padding: px(2).all(),
            ..default()
        },
        children![rune_picture(atlas, rune, false, 30.0)],
    ))
    .observe(
        move |_: On<PointerOver>,
              mut texts: Query<&mut Text>,
              mut described: Query<&mut Described>| {
            if let Ok(mut now) = described.get_mut(preview.text) {
                now.rune = Some(rune);
                preview.write(*now, &mut texts);
            }
        },
    )
    .observe(
        move |_: On<PointerOut>,
              mut texts: Query<&mut Text>,
              mut described: Query<&mut Described>| {
            if let Ok(mut now) = described.get_mut(preview.text) {
                now.rune = None;
                preview.write(*now, &mut texts);
            }
        },
    );
}

/// Attaches the caller's click observer to a spell. Read-only cards omit it.
pub type OnSpell<'a> = &'a dyn Fn(&mut EntityCommands, SpellId);

pub fn draw(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    item: Item,
    on_spell: Option<OnSpell>,
) {
    draw_card(parent, atlas, item, on_spell, true, false);
}

pub(super) fn draw_detail(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    item: Item,
    on_spell: Option<OnSpell>,
) {
    draw_card(parent, atlas, item, on_spell, true, true);
}

/// What somebody else wears. How worn it is remains their business.
pub fn draw_of_another(parent: &mut ChildSpawnerCommands, atlas: &Atlas, item: Item) {
    draw_card(parent, atlas, item, None, false, false);
}

fn draw_card(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    item: Item,
    on_spell: Option<OnSpell>,
    shows_wear: bool,
    detail: bool,
) {
    let def = item.def();
    parent
        .spawn(framed(
            Node {
                width: px(if detail { 410 } else { 352 }),
                ..default()
            },
            Surface::Paper,
        ))
        .with_children(|card| {
            card.spawn((
                Node {
                    padding: px(8).all(),
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    ..default()
                },
                Surface::Ribbon,
                Pickable::IGNORE,
            ))
            .with_children(|header| {
                match Socket::of(item) {
                    Some(socket) => on_seal(header, atlas, item.id, socket, 72.0),
                    None => {
                        header.spawn((
                            Node {
                                width: px(36),
                                height: px(36),
                                flex_shrink: 0.,
                                ..default()
                            },
                            atlas.picture(Sheet::Effects, item_icon(item.id)),
                            Pickable::IGNORE,
                        ));
                    }
                }
                header
                    .spawn((
                        Node {
                            flex_direction: FlexDirection::Column,
                            flex_basis: px(0),
                            flex_grow: 1.,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|title| {
                        title.spawn(label(atlas, def.name, 28.0, GOLD));
                        let kind = match def.slot {
                            Some(slot) => slot.name(),
                            None if Rune::from_item(item.id).is_some() => "Runa",
                            None if def.is_material() => "Materiale",
                            None => "Consumabile",
                        };
                        if let Some(tier) = def.tier {
                            title.spawn(label(
                                atlas,
                                format!("Tier {tier}   {kind}"),
                                20.0,
                                tier_color(tier),
                            ));
                        } else {
                            title.spawn(label(atlas, kind, 20.0, TEXT));
                        }
                        // On the dark ribbon: these colours do not read on paper.
                        if let Some(socket) = Socket::of(item) {
                            title.spawn(label(atlas, socket.text(), 20.0, socket.color()));
                        } else if let Some(rune) = Rune::from_item(item.id) {
                            title.spawn(label(atlas, rune_role(rune), 20.0, rune_color(rune)));
                        }
                        // On one line: the card must fit in the smallest window.
                        let state = Node {
                            column_gap: px(10),
                            align_items: AlignItems::Center,
                            flex_wrap: FlexWrap::Wrap,
                            ..default()
                        };
                        title
                            .spawn((state, Pickable::IGNORE))
                            .with_children(|line| {
                                if item.has_rarity() {
                                    let color = rarity_color(item.rarity);
                                    line.spawn(label(atlas, item.rarity.name(), 18.0, color));
                                }
                                if shows_wear && item.has_wear() {
                                    let left = durability::percent(item.durability);
                                    let color = durability_color(item.durability);
                                    line.spawn(label(
                                        atlas,
                                        format!("Durabilità {left}"),
                                        18.0,
                                        color,
                                    ));
                                }
                            });
                        if item.is_spent() {
                            let line = "Inutilizzabile: va riparata";
                            title.spawn(label(atlas, line, 18.0, RED));
                        }
                    });
            });
            if let Some(line) = tool_line(def).or_else(|| origin_line(def)) {
                card.spawn(paper_text(atlas, line, 18.0));
            }
            if let Some(line) = needed_tool(def) {
                card.spawn(paper_text(atlas, line, 18.0));
            }
            card.spawn(paper_text(atlas, weight_line(item), 18.0));
            if let Some(status) = def.gives.map(StatusId::def) {
                let effect = format!(
                    "{}: {}\nDura {}",
                    status.name,
                    status.describe(),
                    time_text(status.duration)
                );
                card.spawn(label(atlas, effect, 18.0, BUFF));
                if status.persist_death {
                    let line = "Resta anche dopo la morte. Il tempo passa solo mentre giochi";
                    card.spawn(paper_text(atlas, line, 18.0));
                }
            }
            if let Some(attack) = item.attack() {
                let attack = format!("Attacco automatico: {}", attack.describe());
                card.spawn(paper_text(atlas, attack, 18.0));
            }
            let bonuses = bonuses(item);
            if !bonuses.is_empty() {
                card.spawn(paper_text(atlas, bonuses, 18.0));
            }
            if let Some(mount) = def.mount {
                let text = format!(
                    "+{:.0}% velocità in sella   {:.0} vita   arriva in {:.0} secondi",
                    mount.speed * 100.0,
                    mount.health,
                    mount.call
                );
                card.spawn(paper_text(atlas, text, 18.0));
            }
            if let Some(signature) = item.created_by {
                let author = match signature.name() {
                    // Who plays alone has no name.
                    "" => "te",
                    name => name,
                };
                card.spawn(paper_text(atlas, format!("Creato da {author}"), 18.0));
            }
            if def.bound {
                let line = "Resta con te finché non la sostituisci";
                card.spawn(paper_text(atlas, line, 18.0));
            } else if !def.tradable {
                card.spawn(paper_text(atlas, "Non si può vendere", 18.0));
            }
            // Tools, materials and the animals that only run have no spells.
            let Some(first) = item.spell(0) else {
                return;
            };

            // Reserve the same space for every preview so hovering cannot move the buttons.
            let groups = card
                .spawn(Node {
                    flex_direction: if detail { FlexDirection::Column } else { FlexDirection::Row },
                    flex_wrap: if detail { FlexWrap::NoWrap } else { FlexWrap::Wrap },
                    column_gap: px(14),
                    row_gap: px(5),
                    ..default()
                })
                .id();
            // A broken rune gives the effects of no rune.
            let rune = item.active_rune();
            let preview = if detail {
                None
            } else {
            let first_def = first.runic_def(rune);
            let title = card.spawn(paper_text(atlas, first_def.name, 24.0)).id();
            // Without a rune one can see what each of them would do.
            let has_choice = rune.is_none() && item.id.is_runic();
            let choice = has_choice.then(|| {
                card.spawn(Node {
                    align_items: AlignItems::Center,
                    column_gap: px(6),
                    ..default()
                })
                .id()
            });
            let text = card
                .spawn((
                    Described { spell: first, rune },
                    Node {
                        // The longest ones make the card grow.
                        min_height: px(154),
                        ..default()
                    },
                    paper_text(atlas, first_def.describe(), 18.0),
                ))
                .id();
            let preview = Preview { title, text };
            if let Some(choice) = choice {
                card.commands().entity(choice).with_children(|row| {
                    row.spawn(paper_text(atlas, "Con una runa:", 18.0));
                    for rune in [Rune::Fire, Rune::Stone, Rune::Holy] {
                        rune_button(row, atlas, rune, preview);
                    }
                });
            }
            Some(preview)
            };
            card.commands().entity(groups).with_children(|groups| {
                // The animals that fight take the keys of the weapon.
                let place = match def.slot {
                    Some(Slot::Mount) => Some(Slot::Weapon),
                    slot => slot,
                };
                for key in SpellKey::ALL {
                    let (slot, group) = key.source();
                    if Some(slot) != place || def.spells[group].is_empty() {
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
                                Node { width: px(28), ..default() },
                                KeyText::of(Action::Spell(key)),
                                paper_text(atlas, key.label(), 21.0),
                            ));
                            for &spell in def.spells[group] {
                                let chosen = item.spell(group) == Some(spell);
                                spell_button(row, atlas, spell, rune, chosen, (key, preview), on_spell);
                            }
                        });
                }
            });
        });
}

/// "Peso 7 kg", and for a pile what all of it weighs too.
fn weight_line(item: Item) -> String {
    let one = kg_text(item.def().weight);
    match item.count {
        1 => format!("Peso {one} kg"),
        _ => format!("Peso {one} kg l'uno, {} kg in tutto", kg_text(item.weight())),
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
    if !def.is_material() {
        return None;
    }
    if def.name.starts_with("Runa ") {
        return Some("Si mette in un'arma runica, e decide che cosa fanno le sue spell".to_owned());
    }
    if def.name == ItemId::FieldBanner.def().name {
        let uses = "Alzato rafforza la tua parte; serve per dichiarare un assedio \
                    e rivendicare un territorio";
        return Some(uses.to_owned());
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
    (key, preview): (SpellKey, Option<Preview>),
    on_spell: Option<OnSpell>,
) {
    let engraved = rune_on(spell, rune);
    let edge = match engraved {
        // The gold is for the best items, white for what is chosen.
        _ if chosen => Color::WHITE,
        Some(rune) => rune_color(rune),
        None => EDGE,
    };
    // Up to six in a row: the name is in the preview.
    let mut button = row.spawn((
        SpellButton(spell),
        Node {
            align_items: AlignItems::Center,
            justify_content: JustifyContent::Center,
            width: px(46),
            height: px(46),
            border: px(3).all(),
            ..default()
        },
        BackgroundColor(if chosen { SLOT } else { INK }),
        BorderColor::all(edge),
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
    if let Some(rune) = engraved {
        button.with_child(rune_badge(atlas, rune, false, 16.0));
    }
    if let Some(preview) = preview {
    button.observe(
        move |_: On<PointerOver>,
              mut texts: Query<&mut Text>,
              mut described: Query<&mut Described>| {
            if let Ok(mut now) = described.get_mut(preview.text) {
                now.spell = spell;
                preview.write(*now, &mut texts);
            }
        },
    );
    } else {
        button.insert(DetailSpell(key, rune));
    }
    if let Some(attach) = on_spell {
        attach(&mut button, spell);
    }
}
