//! What the player has just got, for a moment beside the spells.

use bevy::{platform::collections::HashMap, prelude::*};

use super::{GOLD, label};
use crate::{
    items::{
        catalog::ItemId,
        inventory::{Inventory, Place},
    },
    online::LocalPlayer,
    render::{DrawSet, atlas::Atlas},
    state::AppState,
};

const MOST_ROWS: usize = 4;
/// Seconds a row stays after its last piece.
const STAY: f32 = 3.0;

#[derive(Clone, Copy, Debug, PartialEq)]
struct Gain {
    item: ItemId,
    count: u32,
    /// Pieces that are now in the bag.
    held: u32,
    left: f32,
}

#[derive(Resource, Default, Debug)]
struct Gains {
    /// How many of each item the player had, wherever they are. Missing before
    /// the first look: what one starts with is no news.
    known: Option<HashMap<ItemId, u32>>,
    /// From the oldest.
    rows: Vec<Gain>,
}

impl Gains {
    fn look(&mut self, inventory: &Inventory) {
        let mut now: HashMap<ItemId, u32> = HashMap::default();
        for (_, item) in inventory.items() {
            *now.entry(item.id).or_default() += u32::from(item.count);
        }
        if let Some(known) = &self.known {
            let mut news: Vec<_> = now
                .iter()
                .map(|(item, count)| (*item, count.saturating_sub(*known.get(item).unwrap_or(&0))))
                .filter(|(_, more)| *more > 0)
                .collect();
            news.sort_by_key(|(item, _)| item.def().name);
            for (item, more) in news {
                self.add(item, more, held(inventory, item));
            }
        }
        self.known = Some(now);
    }

    fn add(&mut self, item: ItemId, more: u32, held: u32) {
        if let Some(row) = self.rows.iter_mut().find(|row| row.item == item) {
            row.count += more;
            row.held = held;
            row.left = STAY;
            return;
        }
        if self.rows.len() == MOST_ROWS {
            self.rows.remove(0);
        }
        self.rows.push(Gain {
            item,
            count: more,
            held,
            left: STAY,
        });
    }

    fn pass(&mut self, seconds: f32) {
        for row in &mut self.rows {
            row.left -= seconds;
        }
        self.rows.retain(|row| row.left > 0.0);
    }

    fn texts(&self) -> Vec<String> {
        let text = |row: &Gain| {
            let def = row.item.def();
            let tier = def.tier.map(|tier| format!(" T{tier}")).unwrap_or_default();
            format!("+{} {}{tier} ({})", row.count, def.name, row.held)
        };
        self.rows.iter().map(text).collect()
    }
}

fn held(inventory: &Inventory, item: ItemId) -> u32 {
    inventory
        .items()
        .filter(|(place, other)| matches!(place, Place::Bag(_)) && other.id == item)
        .map(|(_, other)| u32::from(other.count))
        .sum()
}

#[derive(Component)]
struct List;

pub(super) struct GainsPlugin;

impl Plugin for GainsPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<Gains>()
            .add_systems(OnEnter(AppState::Playing), spawn)
            .add_systems(
                Update,
                (look, draw)
                    .chain()
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), forget);
    }
}

fn forget(mut gains: ResMut<Gains>) {
    *gains = Gains::default();
}

fn spawn(mut commands: Commands) {
    commands.spawn((
        List,
        Node {
            position_type: PositionType::Absolute,
            // Between the small map and the bar of the health.
            right: px(256),
            bottom: px(84),
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::FlexEnd,
            ..default()
        },
        // Under every window.
        GlobalZIndex(-1),
        Pickable::IGNORE,
        DespawnOnExit(AppState::Playing),
    ));
}

fn look(
    time: Res<Time>,
    player: Single<Ref<Inventory>, With<LocalPlayer>>,
    mut gains: ResMut<Gains>,
) {
    gains.pass(time.delta_secs());
    if player.is_changed() {
        gains.look(&player);
    }
}

fn draw(
    mut commands: Commands,
    atlas: Res<Atlas>,
    gains: Res<Gains>,
    list: Single<(Entity, Ref<List>)>,
    mut drawn: Local<Vec<String>>,
) {
    let (list, place) = list.into_inner();
    if place.is_added() {
        drawn.clear();
    }
    let texts = gains.texts();
    if *drawn == texts {
        return;
    }
    let mut list = commands.entity(list);
    list.despawn_children();
    list.with_children(|list| {
        for text in &texts {
            list.spawn((
                Node {
                    padding: UiRect::horizontal(px(8)),
                    border_radius: super::style::ROUND,
                    ..default()
                },
                BackgroundColor(super::INK.with_alpha(0.85)),
                label(&atlas, text.clone(), 21.0, GOLD),
            ));
        }
    });
    *drawn = texts;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::items::{chest::Chest, inventory::Item};

    #[test]
    fn only_what_is_new_is_told() {
        let mut gains = Gains::default();
        let mut inventory = Inventory::default();
        gains.look(&inventory);
        assert!(gains.rows.is_empty(), "one starts with something");

        for _ in 0..2 {
            assert!(inventory.add(Item::new(ItemId::LightWood)));
            gains.look(&inventory);
        }
        let (row, name) = (gains.rows[0], ItemId::LightWood.def().name);
        assert_eq!((row.count, row.held), (2, 2));
        assert_eq!(gains.texts(), [format!("+2 {name} T1 (2)")]);

        // Neither the vault nor the hands are a gain.
        let (place, _) = inventory
            .items()
            .find(|(_, item)| item.id == ItemId::LightWood)
            .unwrap();
        gains.pass(STAY + 0.1);
        for (from, to) in [(place, Place::Vault(3)), (Place::Vault(3), place)] {
            assert!(inventory.swap(from, to, None));
            gains.look(&inventory);
            assert!(gains.rows.is_empty(), "{to:?}");
        }
        assert!(inventory.get(place, &Chest::default()).is_some());
    }

    #[test]
    fn the_oldest_row_leaves_its_place() {
        let mut gains = Gains::default();
        for item in ItemId::ALL.into_iter().take(MOST_ROWS + 1) {
            gains.add(item, 1, 1);
        }
        assert_eq!(gains.rows.len(), MOST_ROWS);
        assert_eq!(gains.rows[0].item, ItemId::ALL[1]);
    }
}
