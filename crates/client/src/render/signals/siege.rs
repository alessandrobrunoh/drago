//! What the siege draws on the ground: the reach of the banners, the empty
//! slots for who can build on them and a ring around the protected core.

use bevy::{ecs::system::SystemParam, prelude::*};

use super::{Signal, warnings::circle};
use crate::{
    combat::{damage::Dead, definition::Shape, shapes::Area},
    input::Building,
    online::LocalPlayer,
    render::{Drawn, territory::guild_color},
    siege::{Banner, Guild, Phase, Plot, Territory},
    world::grid::{Map, tile_center},
};

/// Tiles around a banner where its aura is felt, as the rules say.
const AURA: f32 = 8.0;
const EMPTY: LinearRgba = LinearRgba::new(0.75, 0.75, 0.85, 1.0);
const CHOSEN: LinearRgba = LinearRgba::new(1.0, 0.72, 0.1, 1.0);

#[derive(SystemParam)]
pub(super) struct Siege<'w, 's> {
    territory: Res<'w, Territory>,
    building: Res<'w, Building>,
    me: Query<'w, 's, Option<&'static Guild>, With<LocalPlayer>>,
    banners: Query<'w, 's, (&'static Drawn, &'static Guild), (With<Banner>, Without<Dead>)>,
}

impl Siege<'_, '_> {
    pub(super) fn add(&self, map: &Map, signals: &mut Vec<Signal>) {
        let Some(plot) = map.plot else {
            return;
        };
        for (drawn, guild) in &self.banners {
            signals.push(Signal {
                area: circle(drawn.0, AURA),
                color: guild_color(guild.id).into(),
                inside: None,
                fill: 0.03,
                border: 0.55,
                progress: 0.0,
            });
        }
        if self.territory.core > 0.0 && !matches!(self.territory.phase, Phase::Decisive { .. }) {
            signals.push(Signal {
                area: circle(plot.center, 1.1),
                color: guild_color(self.territory.owner).into(),
                inside: None,
                fill: 0.12,
                border: 0.8,
                progress: 0.0,
            });
        }
        let guild = self.me.single().ok().flatten().copied();
        for slot in 0..Plot::slots().len() as u8 {
            if self.territory.may_build(guild, slot).is_err() {
                continue;
            }
            let color = if self.building.0 == Some(slot) {
                CHOSEN
            } else {
                EMPTY
            };
            signals.push(Signal {
                area: slot_area(plot, slot),
                color,
                inside: None,
                fill: 0.14,
                border: 0.6,
                progress: 0.0,
            });
        }
    }
}

/// The straight run of tiles of a slot, a little shorter to tell it from the
/// next one.
fn slot_area(plot: Plot, slot: u8) -> Area {
    let tiles: Vec<Vec2> = plot.tiles(usize::from(slot)).map(tile_center).collect();
    let count = tiles.len().max(1) as f32;
    let is_row = tiles.windows(2).all(|pair| pair[0].y == pair[1].y);
    Area {
        shape: Shape::Wall {
            length: count - 0.15,
            width: 0.85,
        },
        origin: tiles.iter().sum::<Vec2>() / count,
        // Across the run.
        direction: if is_row { Vec2::Y } else { Vec2::X },
    }
}
