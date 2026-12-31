//! What a tree or a rock gives, written over it while the mouse stays there.

use bevy::prelude::*;
use drago_rules::gathering::{Deposit, is_enough, pieces_left};

use super::{DrawSet, Zoom, atlas::Atlas, names, scene::lens::Foot, snapped};
use crate::{
    config::PIECES,
    input::{Aiming, Harvest, Pointer},
    items::inventory::Inventory,
    online::LocalPlayer,
    state::AppState,
    ui::{RED, TEXT, item_card::needed_tool},
    world::{
        grid::{Map, tile_center},
        iso::LAYER_LABEL,
    },
};

/// Seconds the mouse must stay: in a wood it is always over some tree.
const WAIT: f32 = 0.3;
/// Pixels from the ground to the lowest line. Under it there is the bar of who
/// gathers.
const RISE: f32 = 64.0;
const LINE: f32 = 11.0;

#[derive(Component, Clone, Copy, PartialEq)]
struct HarvestLabel {
    at: IVec2,
    left: u8,
    /// Written in red.
    missing: Option<&'static str>,
}

/// The tile under the mouse, and for how long.
#[derive(Default)]
struct Hover(Option<(IVec2, f32)>);

pub(super) struct HarvestLabelPlugin;

impl Plugin for HarvestLabelPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, show_label.in_set(DrawSet::Effects));
    }
}

fn show_label(
    mut commands: Commands,
    time: Res<Time>,
    map: Res<Map>,
    atlas: Res<Atlas>,
    zoom: Res<Zoom>,
    (pointer, aiming): (Res<Pointer>, Res<Aiming>),
    player: Single<&Inventory, With<LocalPlayer>>,
    deposits: Query<&Deposit>,
    drawn: Query<(Entity, &HarvestLabel)>,
    mut hover: Local<Hover>,
) {
    let under = match pointer.harvest {
        Some(Harvest::Vein(at)) if pointer.character.is_none() && aiming.0.is_none() => Some(at),
        _ => None,
    };
    hover.0 = under.map(|at| match hover.0 {
        Some((before, seconds)) if before == at => (at, seconds + time.delta_secs()),
        _ => (at, 0.0),
    });
    let wanted = hover.0.filter(|(_, seconds)| *seconds >= WAIT);
    let wanted = wanted.and_then(|(at, _)| {
        let vein = map.vein(at)?;
        let missing = if is_enough(vein, player.tool()) {
            None
        } else {
            needed_tool(vein.material().def())
        };
        let left = pieces_left(at, deposits);
        Some((vein, HarvestLabel { at, left, missing }))
    });
    let mut is_there = false;
    for (entity, label) in &drawn {
        if !zoom.is_changed() && wanted.is_some_and(|(_, wanted)| wanted == *label) {
            is_there = true;
        } else {
            commands.entity(entity).despawn();
        }
    }
    let Some((vein, label)) = wanted.filter(|_| !is_there) else {
        return;
    };
    let def = vein.material().def();
    let tier = def.tier.map(|tier| format!(" T{tier}")).unwrap_or_default();
    let text = format!("{}{tier}   {}/{PIECES}", def.name, label.left);
    let place = snapped(&map, tile_center(label.at));
    commands
        .spawn((
            label,
            Foot(tile_center(label.at)),
            Transform::from_translation(place.extend(LAYER_LABEL)),
            Visibility::default(),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|lines| {
            lines.spawn(names::line(&atlas, &zoom, &text, TEXT, RISE + LINE));
            if let Some(missing) = label.missing {
                let color = RED.lighter(0.15);
                lines.spawn(names::line(&atlas, &zoom, missing, color, RISE));
            }
        });
}
