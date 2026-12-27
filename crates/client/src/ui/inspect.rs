//! What there is to know about somebody, beside the fight that goes on.

use bevy::{input::InputSystems, prelude::*};

use super::{
    GOLD, MUTED, SLOT, TEXT, chat::is_not_writing, label, lobby::is_waiting, panel,
    rarity_color::rarity_color, runic::rune_name, scroll, set_text, settings::SettingsWindow,
    style::Surface, text_button, world_map::WorldMap,
};
use crate::{
    actors::{ActorKind, Player, Position},
    combat::{
        damage::{Dead, Health},
        definition::{ActorDef, Control},
        mana::Mana,
        spells::SpellId,
        stats::{Sheet, Stat},
        status::Statuses,
    },
    dungeons::{Slot, masquerade::Guise},
    input::{Notice, Pointer},
    items::{
        catalog::ItemId,
        inventory::{Held, Worn},
        rarity::Rarity,
    },
    keys::Action,
    online::LocalPlayer,
    render::{
        DrawSet,
        atlas::{Atlas, Sheet as Art, item_icon, spell_icon},
        dungeons::Unseen,
    },
    selection::Selection,
    settings::Settings,
    state::AppState,
};

const WIDTH: f32 = 390.0;
/// Under the badges.
const TOP: f32 = 132.0;
/// Health and mana are apart, with what is left of them.
const STATS: [Stat; 5] = [
    Stat::Damage,
    Stat::PhysicalDefence,
    Stat::MagicDefence,
    Stat::Speed,
    Stat::AttackSpeed,
];

#[derive(Resource, Default, Debug)]
pub struct InspectWindow(pub Option<Entity>);

#[derive(Clone, Copy, Debug, PartialEq)]
enum Tone {
    Name,
    Title,
    Plain,
    Dim,
    /// A piece of equipment, with its icon and the colour of its rarity.
    Gear(ItemId, Rarity),
    Spell(SpellId),
}

impl Tone {
    fn look(self) -> (f32, Color) {
        match self {
            Self::Name => (28.0, GOLD),
            Self::Title => (21.0, GOLD),
            Self::Plain => (21.0, TEXT),
            Self::Dim => (18.0, MUTED),
            Self::Gear(_, rarity) => (22.0, rarity_color(rarity)),
            Self::Spell(_) => (22.0, TEXT),
        }
    }
}

type Line = (Tone, String);

/// What is on the screen: only the words change while it stays the same.
#[derive(Component)]
struct Page(Entity, Vec<Tone>);

#[derive(Component)]
struct LineText(usize);

pub(super) struct InspectPlugin;

impl Plugin for InspectPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<InspectWindow>()
            .add_systems(
                PreUpdate,
                close
                    .after(InputSystems)
                    .run_if(in_state(AppState::Playing))
                    .run_if(is_not_writing),
            )
            .add_systems(
                Update,
                (
                    use_key
                        .run_if(is_not_writing)
                        .run_if(not(is_waiting))
                        .run_if(|window: Res<SettingsWindow>| !window.is_open)
                        .run_if(|map: Res<WorldMap>| !map.is_open),
                    drop_lost,
                    draw,
                )
                    .chain()
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut window: ResMut<InspectWindow>) {
    window.0 = None;
}

fn close(mut keys: ResMut<ButtonInput<KeyCode>>, mut window: ResMut<InspectWindow>) {
    // The same press must not close the inventory or open settings.
    if window.0.is_some() && keys.clear_just_pressed(KeyCode::Escape) {
        window.0 = None;
    }
}

fn use_key(
    keys: Res<ButtonInput<KeyCode>>,
    settings: Res<Settings>,
    selection: Res<Selection>,
    pointer: Res<Pointer>,
    mut window: ResMut<InspectWindow>,
    mut notices: MessageWriter<Notice>,
) {
    if !keys.just_pressed(settings.keys.of(Action::Inspect)) {
        return;
    }
    if window.0.take().is_some() {
        return;
    }
    window.0 = selection.0.or(pointer.character);
    if window.0.is_none() {
        notices.write(Notice("Seleziona chi vuoi ispezionare"));
    }
}

/// Who falls or goes out of sight cannot be looked at any more.
fn drop_lost(
    mut window: ResMut<InspectWindow>,
    standing: Query<(), (With<ActorKind>, Without<Dead>, Without<Unseen>)>,
) {
    if window.0.is_some_and(|entity| !standing.contains(entity)) {
        window.0 = None;
    }
}

type Seen = (
    &'static ActorKind,
    Option<&'static Player>,
    Option<&'static Guise>,
    &'static Health,
    Option<&'static Mana>,
    Option<&'static Held>,
    Option<&'static Worn>,
    &'static Statuses,
);

fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    window: Res<InspectWindow>,
    characters: Query<Seen>,
    me: Single<&Position, With<LocalPlayer>>,
    pages: Query<(Entity, &Page)>,
    mut texts: Query<(&LineText, &mut Text)>,
) {
    let shown = window
        .0
        .and_then(|entity| Some((entity, characters.get(entity).ok()?)));
    let Some((entity, seen)) = shown else {
        for (page, _) in &pages {
            commands.entity(page).despawn();
        }
        return;
    };
    let lines = describe(seen, Slot::at(me.0).is_some());
    let tones = || lines.iter().map(|(tone, _)| *tone);
    if let Ok((_, page)) = pages.single()
        && page.0 == entity
        && page.1.iter().copied().eq(tones())
    {
        for (line, mut text) in &mut texts {
            set_text(&mut text, lines[line.0].1.clone());
        }
        return;
    }
    for (page, _) in &pages {
        commands.entity(page).despawn();
    }
    let page = Page(entity, tones().collect());
    spawn(&mut commands, &atlas, page, lines);
}

fn spawn(commands: &mut Commands, atlas: &Atlas, page: Page, lines: Vec<Line>) {
    commands
        .spawn((
            page,
            Node {
                position_type: PositionType::Absolute,
                left: px(14),
                top: px(TOP),
                bottom: px(16),
                width: px(WIDTH),
                flex_direction: FlexDirection::Column,
                ..default()
            },
            GlobalZIndex(2),
            Pickable::IGNORE,
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|place| {
            place
                .spawn(panel(Node {
                    max_height: percent(100),
                    padding: px(10).all(),
                    ..default()
                }))
                .with_children(|window| {
                    // The first line is the name.
                    let mut lines = lines.into_iter().enumerate();
                    window
                        .spawn((
                            Node {
                                padding: UiRect::axes(px(10), px(6)),
                                justify_content: JustifyContent::SpaceBetween,
                                align_items: AlignItems::Center,
                                flex_shrink: 0.0,
                                ..default()
                            },
                            Surface::Ribbon,
                        ))
                        .with_children(|header| {
                            if let Some((index, line)) = lines.next() {
                                spawn_line(header, atlas, index, line);
                            }
                            text_button(header, atlas, "X", SLOT).observe(
                                |_: On<PointerClick>, mut window: ResMut<InspectWindow>| {
                                    window.0 = None;
                                },
                            );
                        });
                    window
                        .spawn((
                            Node {
                                flex_direction: FlexDirection::Column,
                                row_gap: px(2),
                                overflow: Overflow::scroll_y(),
                                min_height: px(0),
                                ..default()
                            },
                            ScrollPosition::default(),
                        ))
                        .observe(scroll)
                        .with_children(|list| {
                            for (index, line) in lines {
                                spawn_line(list, atlas, index, line);
                            }
                        });
                });
        });
}

fn spawn_line(parent: &mut ChildSpawnerCommands, atlas: &Atlas, index: usize, (tone, text): Line) {
    let (size, color) = tone.look();
    let icon = match tone {
        Tone::Gear(item, _) => Some(item_icon(item)),
        Tone::Spell(spell) => Some(spell_icon(spell)),
        _ => None,
    };
    if let Some(frame) = icon {
        parent
            .spawn((
                Node {
                    flex_shrink: 0.,
                    align_items: AlignItems::Center,
                    column_gap: px(8),
                    padding: UiRect::axes(px(6), px(2)),
                    ..default()
                },
                BackgroundColor(super::INK),
                Pickable::IGNORE,
            ))
            .with_children(|row| {
                row.spawn((
                    Node {
                        width: px(36),
                        height: px(36),
                        flex_shrink: 0.,
                        ..default()
                    },
                    atlas.picture(Art::Effects, frame),
                    Pickable::IGNORE,
                ));
                row.spawn((LineText(index), label(atlas, text, size, color)));
            });
        return;
    }
    parent.spawn((
        LineText(index),
        Node {
            flex_shrink: 0.0,
            margin: if tone == Tone::Title {
                px(5).top()
            } else {
                UiRect::ZERO
            },
            ..default()
        },
        label(atlas, text, size, color),
    ));
}

/// In a dungeon a player and who only looks like one are told in the same way,
/// or this window would find the Faceless.
fn describe(
    (kind, player, guise, health, mana, held, worn, statuses): <Seen as bevy::ecs::query::QueryData>::Item<'_, '_>,
    is_in_dungeon: bool,
) -> Vec<Line> {
    let def = kind.def();
    let is_person = player.is_some() || guise.is_some();
    let hides = guise.is_some() || (player.is_some() && is_in_dungeon);
    let name = match (guise, player) {
        (Some(guise), _) => guise.0.clone(),
        (_, Some(player)) if !player.name.is_empty() => player.name.clone(),
        _ => def.name.to_owned(),
    };
    let mut lines = vec![(Tone::Name, name)];
    let mut say = |tone, text: String| lines.push((tone, text));
    let (current, max) = (health.current.ceil(), health.max);
    say(Tone::Plain, format!("Vita: {current:.0} / {max:.0}"));
    if let Some(mana) = mana.filter(|mana| !hides && mana.max > 0.0) {
        let (current, max) = (mana.current.floor(), mana.max);
        say(Tone::Plain, format!("Mana: {current:.0} / {max:.0}"));
    }
    if hides {
        let weapon = held.and_then(|held| held.0);
        let name = weapon.map_or("nessuna", |weapon| weapon.def().name);
        say(Tone::Plain, format!("Arma: {name}"));
    } else if is_person {
        say(Tone::Title, "Equipaggiamento".to_owned());
        for piece in worn.iter().flat_map(|worn| &worn.0) {
            let def = piece.id.def();
            let tier = def.tier.map(|tier| format!(" T{tier}")).unwrap_or_default();
            let rarity = def
                .tier
                .map(|_| format!("   {}", piece.rarity.name()))
                .unwrap_or_default();
            let set = match piece.rune {
                Some(_) if piece.is_rune_broken => "   Runa distrutta".to_owned(),
                Some(rune) => format!("   Runa {}", rune_name(rune)),
                None if piece.id.is_runic() => "   Senza runa".to_owned(),
                None => String::new(),
            };
            let line = format!("{}{tier}{rarity}{set}", def.name);
            say(Tone::Gear(piece.id, piece.rarity), line);
            let rune = piece.rune.filter(|_| !piece.is_rune_broken);
            for &spell in &piece.spells {
                say(Tone::Spell(spell), spell.runic_def(rune).name.to_owned());
            }
        }
    } else {
        for (tone, text) in values(def, statuses) {
            say(tone, text);
        }
    }
    if hides {
        return lines;
    }
    if statuses.iter().next().is_some() {
        say(Tone::Title, "Effetti".to_owned());
    }
    for status in statuses.iter() {
        let level = match status.level() {
            0 | 1 => String::new(),
            level => format!(" x{level}"),
        };
        let left = status.remaining.max(0.0).ceil();
        let name = status.def.name;
        say(Tone::Plain, format!("{name}{level}   {left:.0} s"));
        say(Tone::Dim, status.describe());
    }
    if !is_person {
        say(Tone::Title, "Spell".to_owned());
        for spell in def.spells {
            say(Tone::Spell(*spell), spell.def().name.to_owned());
            say(Tone::Dim, spell.def().describe());
        }
    }
    lines
}

/// How strong an enemy is right now.
fn values(def: &ActorDef, statuses: &Statuses) -> Vec<Line> {
    let sheet = Sheet(def.stats);
    let mut lines: Vec<Line> = STATS
        .into_iter()
        .map(|stat| {
            let value = stat.show(stat.now(&sheet, statuses));
            (Tone::Plain, format!("{}: {value}", stat.name()))
        })
        .collect();
    if let Some(attack) = &def.attack {
        lines.push((Tone::Plain, format!("Attacco: {}", attack.describe())));
    }
    if !def.immune_to.is_empty() {
        let names: Vec<_> = def.immune_to.iter().copied().map(Control::name).collect();
        lines.push((Tone::Plain, format!("Immune a: {}", names.join(", "))));
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{inventory::Item, worn_piece::WornPiece};

    /// What one reads about somebody who holds a sword, without the values.
    fn labels(
        kind: ActorKind,
        player: Option<&Player>,
        guise: Option<&Guise>,
        is_in_dungeon: bool,
    ) -> Vec<(Tone, String)> {
        let (health, mana) = (Health::full(100.0), Mana::full(100.0));
        let held = Held(Some(ItemId::Sword));
        let mut sword = WornPiece::from(&Item::new(ItemId::Sword));
        sword.spells = vec![SpellId::Slash];
        let worn = Worn(vec![sword]);
        let seen = (
            &kind,
            player,
            guise,
            &health,
            Some(&mana),
            Some(&held),
            player.is_some().then_some(&worn),
            &Statuses::default(),
        );
        describe(seen, is_in_dungeon)
    }

    #[test]
    fn a_mask_reads_like_the_person_next_to_it() {
        let player = Player {
            id: 1,
            name: "Anna".to_owned(),
        };
        let guise = Guise("Anna".to_owned());
        let person = labels(ActorKind::Player, Some(&player), None, true);
        let mask = labels(ActorKind::MaskedBlade, None, Some(&guise), true);
        assert_eq!(person, mask);
        assert_eq!(person.len(), 3);

        // Outside there is nobody to protect.
        let outside = labels(ActorKind::Player, Some(&player), None, false);
        assert!(outside.iter().any(|(_, text)| text.starts_with("Mana")));
        let slash = SpellId::Slash.def().name;
        assert!(outside.iter().any(|(_, text)| text == slash));
        assert!(!person.iter().any(|(_, text)| text == slash));
    }

    #[test]
    fn an_enemy_tells_everything_it_can_do() {
        let lines = labels(ActorKind::Goblin, None, None, false);
        let has = |start: &str| lines.iter().any(|(_, text)| text.starts_with(start));
        for spell in ActorKind::Goblin.def().spells {
            assert!(has(spell.def().name));
        }
        assert!(has("Difesa fisica") && has("Attacco: "));
    }
}
