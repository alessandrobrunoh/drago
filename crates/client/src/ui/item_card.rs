//! An item and its choices, independent of where the item is kept.

use bevy::prelude::*;

use super::{
    BUFF, DEBUFF, EDGE, GOLD, INK, RED, SLOT, TEXT,
    durability_bar::durability_color,
    framed, label,
    rarity_color::rarity_color,
    runic::{Socket, on_seal, rune_badge, rune_name, rune_on, rune_picture, rune_role},
    statuses::time_text,
    style::{INNER, PaperChange, Surface, paper_muted, paper_text},
    weight::kg_text,
};
use crate::{
    combat::{
        definition::number,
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
    draw_card(parent, atlas, item, on_spell, true);
}

/// What somebody else wears. How worn it is remains their business.
pub fn draw_of_another(parent: &mut ChildSpawnerCommands, atlas: &Atlas, item: Item) {
    draw_card(parent, atlas, item, None, false);
}

/// The card with all the words, and the spell under the pointer in it.
fn draw_card(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    item: Item,
    on_spell: Option<OnSpell>,
    shows_wear: bool,
) {
    let def = item.def();
    parent
        .spawn(framed(
            Node {
                width: px(352),
                ..default()
            },
            Surface::Paper,
        ))
        .with_children(|card| {
            card.spawn(ribbon()).with_children(|header| {
                match Socket::of(item) {
                    Some(socket) => on_seal(header, atlas, item.id, socket, 72.0),
                    None => {
                        header.spawn(icon(atlas, item.id, 36.0));
                    }
                }
                title(header, atlas, item, shows_wear);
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
                card.spawn(paper_text(atlas, effect, 18.0));
                if status.persist_death {
                    card.spawn(paper_text(atlas, PERSISTS, 18.0));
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
            if let Some(line) = author_line(item) {
                card.spawn(paper_text(atlas, line, 18.0));
            }
            if let Some(line) = trade_line(def) {
                card.spawn(paper_text(atlas, line, 18.0));
            }
            // Tools, materials and the animals that only run have no spells.
            let Some(first) = item.spell(0) else {
                return;
            };

            // Reserve the same space for every preview so hovering cannot move the buttons.
            let groups = card
                .spawn(Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(14),
                    row_gap: px(5),
                    ..default()
                })
                .id();
            // A broken rune gives the effects of no rune.
            let rune = item.active_rune();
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
                    for rune in Rune::ALL {
                        rune_button(row, atlas, rune, preview);
                    }
                });
            }
            card.commands().entity(groups).with_children(|groups| {
                spell_rows(groups, atlas, item, Some(preview), on_spell);
            });
        });
}

/// The card of one's own item, made to be read at a glance: the numbers in a
/// table, next to the difference from what is worn in the same place.
pub(super) fn draw_detail(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    item: Item,
    worn: Option<Item>,
    on_spell: Option<OnSpell>,
) {
    let def = item.def();
    let worn = worn.filter(|worn| compares(item, *worn));
    parent
        .spawn(framed(
            Node {
                width: px(410),
                ..default()
            },
            Surface::Paper,
        ))
        .with_children(|card| {
            card.spawn(ribbon()).with_children(|header| {
                let edge = if item.has_rarity() {
                    rarity_color(item.rarity)
                } else {
                    EDGE
                };
                header
                    .spawn((
                        Node {
                            border: px(3).all(),
                            padding: px(3).all(),
                            flex_shrink: 0.,
                            ..default()
                        },
                        BackgroundColor(INK),
                        BorderColor::all(edge),
                        Pickable::IGNORE,
                    ))
                    .with_children(|frame| match Socket::of(item) {
                        // Twice the seal, and the icon on it three times.
                        Some(socket) => on_seal(frame, atlas, item.id, socket, 96.0),
                        None => {
                            frame.spawn(icon(atlas, item.id, 54.0));
                        }
                    });
                title(header, atlas, item, true);
            });
            if let Some(line) = tool_line(def).or_else(|| origin_line(def)) {
                card.spawn(paper_text(atlas, line, 18.0));
            }
            if let Some(line) = needed_tool(def) {
                card.spawn(paper_text(atlas, line, 18.0));
            }
            if let Some(status) = def.gives.map(StatusId::def) {
                let effect = format!(
                    "{}: {}\nDura {}",
                    status.name,
                    status.describe(),
                    time_text(status.duration)
                );
                card.spawn(paper_text(atlas, effect, 18.0));
                if status.persist_death {
                    card.spawn(paper_muted(atlas, PERSISTS, 18.0));
                }
            }
            // No key of the spell bar shows the spell of a potion.
            if def.slot == Some(Slot::Potion)
                && let Some(spell) = item.spell(0).map(|spell| spell.def())
            {
                let text = format!("{}: {}", spell.name, spell.describe());
                card.spawn(paper_text(atlas, text, 18.0));
            }
            table(card, atlas, item, worn);
            // The animals that fight take the keys of the weapon.
            let place = spell_place(def);
            let has_spells = SpellKey::ALL.into_iter().any(|key| {
                let (slot, group) = key.source();
                Some(slot) == place
                    && def
                        .spells
                        .get(group)
                        .is_some_and(|spells| !spells.is_empty())
            });
            if has_spells {
                card.spawn((
                    Node {
                        height: px(2),
                        ..default()
                    },
                    BackgroundColor(EDGE),
                    Pickable::IGNORE,
                ));
                card.spawn(Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(4),
                    ..default()
                })
                .with_children(|groups| spell_rows(groups, atlas, item, None, on_spell));
            }
            card.spawn((
                Node {
                    flex_wrap: FlexWrap::Wrap,
                    column_gap: px(14),
                    ..default()
                },
                Pickable::IGNORE,
            ))
            .with_children(|notes| {
                let lines = [
                    Some(weight_line(item)),
                    author_line(item),
                    trade_line(def).map(str::to_owned),
                ];
                for line in lines.into_iter().flatten() {
                    notes.spawn(paper_muted(atlas, line, 18.0));
                }
            });
        });
}

const PERSISTS: &str = "Resta anche dopo la morte. Il tempo passa solo mentre giochi";

/// The dark strip at the top of a card.
fn ribbon() -> impl Bundle {
    (
        Node {
            padding: px(8).all(),
            align_items: AlignItems::Center,
            column_gap: px(8),
            ..default()
        },
        // Dark in both themes, for words of every colour.
        Surface::Trim,
        BackgroundColor(INK),
        Pickable::IGNORE,
    )
}

fn icon(atlas: &Atlas, id: ItemId, side: f32) -> impl Bundle {
    (
        Node {
            width: px(side),
            height: px(side),
            flex_shrink: 0.,
            ..default()
        },
        atlas.picture(Sheet::Icons, item_icon(id)),
        Pickable::IGNORE,
    )
}

/// Name, tier and kind, rune, rarity and durability.
fn title(header: &mut ChildSpawnerCommands, atlas: &Atlas, item: Item, shows_wear: bool) {
    let def = item.def();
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
                        line.spawn(label(atlas, format!("Durabilità {left}"), 18.0, color));
                    }
                });
            if item.is_spent() {
                let line = "Inutilizzabile: va riparata";
                title.spawn(label(atlas, line, 18.0, RED));
            }
        });
}

/// A number of an item that can be compared.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Measure {
    AttackDamage,
    AttackEvery,
    AttackRange,
    Bonus(Stat),
    MountSpeed,
    MountHealth,
    MountCall,
}

impl Measure {
    /// In the order of the table.
    fn all() -> impl Iterator<Item = Self> {
        [Self::AttackDamage, Self::AttackEvery, Self::AttackRange]
            .into_iter()
            .chain(Stat::ALL.into_iter().map(Self::Bonus))
            .chain([Self::MountSpeed, Self::MountHealth, Self::MountCall])
    }

    fn is_attack(self) -> bool {
        matches!(
            self,
            Self::AttackDamage | Self::AttackEvery | Self::AttackRange
        )
    }

    fn name(self) -> &'static str {
        match self {
            Self::AttackDamage => "Danno per colpo",
            Self::AttackEvery => "Un colpo ogni",
            Self::AttackRange => "Gittata",
            Self::Bonus(stat) => stat.name(),
            Self::MountSpeed => "Velocità in sella",
            Self::MountHealth => "Vita in sella",
            Self::MountCall => "Arriva in",
        }
    }

    /// Nothing when the item does not have it.
    fn of(self, item: Item) -> Option<f32> {
        let mount = item.def().mount;
        match self {
            Self::AttackDamage => item.attack().map(|attack| attack.damage),
            Self::AttackEvery => item.attack().map(|attack| attack.every),
            Self::AttackRange => item.attack().map(|attack| attack.range),
            Self::Bonus(stat) => Some(stat.of(&item.stats())).filter(|value| *value != 0.0),
            Self::MountSpeed => mount.map(|mount| mount.speed),
            Self::MountHealth => mount.map(|mount| mount.health),
            Self::MountCall => mount.map(|mount| mount.call),
        }
    }

    fn show(self, value: f32) -> String {
        match self {
            Self::AttackDamage | Self::MountHealth => number(value),
            Self::AttackEvery | Self::MountCall => format!("{} s", number(value)),
            Self::AttackRange => format!("{} caselle", number(value)),
            Self::Bonus(stat @ (Stat::PhysicalDefence | Stat::MagicDefence)) => {
                format!("+{}", stat.show(value))
            }
            Self::Bonus(stat) => stat.show_bonus(value),
            Self::MountSpeed => format!("{:+.0}%", value * 100.0),
        }
    }

    /// The difference from what is worn, without the unit where it is long.
    fn change(self, difference: f32) -> String {
        let signed = |value: f32| {
            let sign = if value < 0.0 { "-" } else { "+" };
            format!("{sign}{}", number(value.abs()))
        };
        match self {
            Self::AttackEvery | Self::MountCall => format!("{} s", signed(difference)),
            Self::AttackDamage | Self::AttackRange | Self::MountHealth => signed(difference),
            Self::Bonus(Stat::ManaRegen) => signed(difference),
            Self::Bonus(stat) => stat.show_bonus(difference),
            Self::MountSpeed => format!("{:+.0}%", difference * 100.0),
        }
    }

    /// Nothing when more is neither better nor worse.
    fn is_better(self, difference: f32) -> Option<bool> {
        match self {
            Self::Bonus(Stat::Threat) => None,
            // Sooner is better.
            Self::AttackEvery | Self::MountCall => Some(difference < 0.0),
            _ => Some(difference > 0.0),
        }
    }
}

/// A line of the table.
#[derive(Debug, PartialEq)]
struct Row {
    measure: Measure,
    /// Nothing for what only the worn item has, and would be lost.
    value: Option<f32>,
    /// From what is worn, when there is something to say.
    difference: Option<f32>,
}

/// Whether it makes sense to say how an item differs from the worn one: only for
/// weapons, clothes, animals and tools, and not with itself.
fn compares(item: Item, worn: Item) -> bool {
    let slot = item.def().slot;
    let is_gear = matches!(
        slot,
        Some(Slot::Weapon | Slot::Helmet | Slot::Armor | Slot::Shoes | Slot::Mount | Slot::Tool)
    );
    is_gear && slot == worn.def().slot && item != worn
}

/// The numbers of an item, against those of `worn` if there is one.
fn rows(item: Item, worn: Option<Item>) -> Vec<Row> {
    let worn = worn.filter(|worn| compares(item, *worn));
    Measure::all()
        .filter_map(|measure| {
            let value = measure.of(item);
            let old = worn.and_then(|worn| measure.of(worn));
            if value.is_none() && old.is_none() {
                return None;
            }
            let difference = worn.and_then(|_| match measure {
                // Without one of the two attacks there is no rhythm to compare.
                Measure::AttackEvery | Measure::AttackRange => Some(value? - old?),
                _ => Some(value.unwrap_or(0.0) - old.unwrap_or(0.0)),
            });
            // What rounds to nothing is not told.
            let difference = difference.filter(|&difference| {
                let text = measure.change(difference);
                text.contains(|letter: char| ('1'..='9').contains(&letter))
            });
            Some(Row {
                measure,
                value,
                difference,
            })
        })
        .collect()
}

/// Names on the left, values on the right.
fn table(card: &mut ChildSpawnerCommands, atlas: &Atlas, item: Item, worn: Option<Item>) {
    let rows = rows(item, worn);
    if rows.is_empty() {
        return;
    }
    card.spawn((
        Node {
            flex_direction: FlexDirection::Column,
            ..default()
        },
        Pickable::IGNORE,
    ))
    .with_children(|table| {
        if let Some(worn) = worn {
            let def = worn.def();
            let tier = def
                .tier
                .map_or_else(String::new, |tier| format!(" (tier {tier})"));
            let line = format!("Rispetto a: {}{tier}", def.name);
            table.spawn(paper_muted(atlas, line, 18.0));
        }
        let mut is_headed = false;
        for row in rows {
            if row.measure.is_attack() && !is_headed {
                is_headed = true;
                let attack = item
                    .attack()
                    .or_else(|| worn.and_then(|worn| worn.attack()));
                let school = attack.map_or("", |attack| attack.school.name());
                let line = format!("Attacco automatico, danni {school}");
                table.spawn(paper_muted(atlas, line, 18.0));
            }
            table
                .spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(8),
                        ..default()
                    },
                    Pickable::IGNORE,
                ))
                .with_children(|line| {
                    line.spawn((
                        Node {
                            flex_grow: 1.0,
                            ..default()
                        },
                        paper_text(atlas, row.measure.name(), 18.0),
                    ));
                    let value = row
                        .value
                        .map_or_else(|| "—".to_owned(), |value| row.measure.show(value));
                    line.spawn(paper_text(atlas, value, 18.0));
                    if worn.is_none() {
                        return;
                    }
                    line.spawn((
                        Node {
                            width: px(72),
                            justify_content: JustifyContent::FlexEnd,
                            ..default()
                        },
                        Pickable::IGNORE,
                    ))
                    .with_children(|place| {
                        let Some(difference) = row.difference else {
                            return;
                        };
                        let text = row.measure.change(difference);
                        match row.measure.is_better(difference) {
                            Some(true) => {
                                place.spawn((PaperChange::Better, paper_change(atlas, text)));
                            }
                            Some(false) => {
                                place.spawn((PaperChange::Worse, paper_change(atlas, text)));
                            }
                            None => {
                                place.spawn(paper_muted(atlas, text, 18.0));
                            }
                        }
                    });
                });
        }
    });
}

/// Words whose colour is given by their [`PaperChange`].
fn paper_change(atlas: &Atlas, text: String) -> impl Bundle {
    (
        Text::new(text),
        atlas.interface_font(18.0),
        TextColor::default(),
        Pickable::IGNORE,
    )
}

/// The slot whose keys cast the spells of an item.
fn spell_place(def: &ItemDef) -> Option<Slot> {
    match def.slot {
        Some(Slot::Mount) => Some(Slot::Weapon),
        slot => slot,
    }
}

/// A row of buttons for each key. Without a preview the spells are those of a
/// detail card, and what one does is told beside it.
fn spell_rows(
    groups: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    item: Item,
    preview: Option<Preview>,
    on_spell: Option<OnSpell>,
) {
    let def = item.def();
    // A broken rune gives the effects of no rune.
    let rune = item.active_rune();
    let place = spell_place(def);
    for key in SpellKey::ALL {
        let (slot, group) = key.source();
        let spells = def.spells.get(group).copied().unwrap_or_default();
        if Some(slot) != place || spells.is_empty() {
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
                    Node {
                        width: px(28),
                        ..default()
                    },
                    KeyText::of(Action::Spell(key)),
                    paper_text(atlas, key.label(), 21.0),
                ));
                for &spell in spells {
                    let chosen = item.spell(group) == Some(spell);
                    spell_button(row, atlas, spell, rune, chosen, (key, preview), on_spell);
                }
            });
    }
}

/// "Peso 7 kg", and for a pile what all of it weighs too.
fn weight_line(item: Item) -> String {
    let one = kg_text(item.def().weight);
    match item.count {
        1 => format!("Peso {one} kg"),
        _ => format!(
            "Peso {one} kg l'uno, {} kg in tutto",
            kg_text(item.weight())
        ),
    }
}

fn author_line(item: Item) -> Option<String> {
    let author = match item.created_by?.name() {
        // Who plays alone has no name.
        "" => "te".to_owned(),
        name => name.to_owned(),
    };
    Some(format!("Creato da {author}"))
}

/// Whether it can leave its owner, when it cannot.
fn trade_line(def: &ItemDef) -> Option<&'static str> {
    if def.bound {
        Some("Resta con te finché non la sostituisci")
    } else if !def.tradable {
        Some("Non si può vendere")
    } else {
        None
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
    let mut picture = atlas.picture(Sheet::Icons, spell_icon(spell));
    // In a detail card the others step back, and the chosen one stands out.
    if preview.is_none() && !chosen {
        picture.color = Color::srgb(0.45, 0.45, 0.45);
    }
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
                width: px(38),
                height: px(38),
                border_radius: INNER,
                ..default()
            },
            picture,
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

#[cfg(test)]
mod tests {
    use super::*;

    fn row(rows: &[Row], stat: Stat) -> &Row {
        rows.iter()
            .find(|row| row.measure == Measure::Bonus(stat))
            .expect("the stat is in the table")
    }

    #[test]
    fn a_better_piece_says_how_much_better() {
        let (old, new) = (
            Item::new(ItemId::LeatherHelmet),
            Item::new(ItemId::LeatherHelmet2),
        );
        let up = rows(new, Some(old));
        let health = row(&up, Stat::Health);
        assert_eq!((health.value, health.difference), (Some(70.0), Some(20.0)));
        assert_eq!(health.measure.is_better(20.0), Some(true));
        let down = rows(old, Some(new));
        assert_eq!(row(&down, Stat::Health).difference, Some(-20.0));
    }

    #[test]
    fn what_would_be_lost_is_in_the_table() {
        let sword = Item::new(ItemId::RunicSabre);
        let helmet = Item::new(ItemId::LeatherHelmet);
        // Another place: nothing to compare with.
        assert!(
            rows(sword, Some(helmet))
                .iter()
                .all(|row| row.difference.is_none())
        );
        let lost = rows(Item::new(ItemId::ClothHood), Some(helmet))
            .into_iter()
            .filter(|row| row.value.is_none())
            .collect::<Vec<_>>();
        assert!(!lost.is_empty());
        assert!(
            lost.iter()
                .all(|row| row.difference.is_some_and(|change| change < 0.0))
        );
    }

    #[test]
    fn no_comparison_with_itself_or_for_what_is_consumed() {
        let helmet = Item::new(ItemId::LeatherHelmet);
        assert!(!compares(helmet, helmet));
        assert!(
            rows(helmet, Some(helmet))
                .iter()
                .all(|row| row.difference.is_none())
        );
        let elixir = Item::new(ItemId::FameElixir);
        assert!(!compares(elixir, Item::stack(ItemId::FameElixir, 2)));
    }
}
