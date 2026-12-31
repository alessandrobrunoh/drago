//! Characters, chest and items on the ground: which frame to show and where.

mod animate;
mod attached;
mod clips;
mod dress;
mod items;
mod mounts;
#[cfg(test)]
mod tests;

pub use animate::{OWN_TURN, TURN, Visual, turn_towards};
pub(crate) use attached::aura_color;
pub use clips::{Act, Gesture};
pub use mounts::OwnAnimal;

use std::f32::consts::FRAC_PI_4;

use bevy::prelude::*;

use super::{
    DrawSet,
    atlas::{Frame, Sheet},
    frames,
};
use crate::{
    actors::ActorKind,
    combat::definition::AttackDef,
    dungeons::masquerade::Guise,
    items::{catalog::ItemId, inventory::Held},
    mounts::Riding,
    net::Online,
    state::AppState,
};
use animate::{animate, glide_shoves, read_events};
use attached::{
    add_details, place_shadows, show_rune, show_weapon, update_auras, update_bars, update_stars,
};
use clips::VIEW;
use dress::dress_characters;
pub use items::pile_picture;
use items::{dress_piles, dress_sacks, spawn_chest, update_chest};
use mounts::{animate_animals, dress_animals, show_sign};

const BAR_WIDTH: f32 = 20.0;

/// Seconds for each frame of who stands still.
const IDLE_FRAME: f32 = 0.17;

/// Remote players replicate the weapon and the animal, not their full equipment
/// sheet.
pub(crate) fn attack_of(
    kind: ActorKind,
    held: Option<&Held>,
    riding: Option<&Riding>,
) -> Option<AttackDef> {
    if let Some(riding) = riding {
        return riding.animal.def().attack;
    }
    held.and_then(|held| held.0)
        .and_then(|item| item.def().attack)
        .or(kind.def().attack)
}

/// A step on the ground, to raise some dust and to be heard.
#[derive(Message, Clone, Copy, Debug)]
pub struct Footstep {
    pub at: Vec2,
    pub kind: ActorKind,
    /// Whose feet they are, in the saddle.
    pub animal: Option<ItemId>,
}

/// Somebody struck the tree or the rock on this tile, to gather from it.
#[derive(Message, Clone, Copy, Debug)]
pub struct Blow(pub IVec2);

#[derive(Component)]
struct Shadow;
#[derive(Component)]
struct WeaponSprite;
/// Whose health a bar shows.
#[derive(Component, Clone, Copy, Debug, PartialEq, Eq)]
enum Bar {
    Own,
    Animal,
}
#[derive(Component)]
struct BarFill;
#[derive(Component)]
struct Stars;
/// Glow around the feet of who has a status.
#[derive(Component)]
struct Aura;

pub struct SpritesPlugin;

impl Plugin for SpritesPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<Footstep>()
            .add_message::<Blow>()
            .add_systems(OnEnter(AppState::Playing), spawn_chest)
            .add_systems(
                Update,
                (
                    (
                        dress_characters,
                        dress_animals,
                        dress_sacks,
                        dress_piles,
                        add_details,
                    )
                        .chain()
                        .in_set(DrawSet::Dress),
                    (read_events, glide_shoves.run_if(resource_exists::<Online>))
                        .chain()
                        .before(super::interpolate)
                        .before(super::follow_updates)
                        .in_set(DrawSet::Place),
                    (
                        animate,
                        animate_animals,
                        place_shadows,
                        show_weapon,
                        show_rune,
                        update_bars,
                        update_stars,
                        update_auras,
                        update_chest,
                    )
                        .chain()
                        .in_set(DrawSet::Place)
                        .after(super::follow_player),
                    show_sign.in_set(DrawSet::Effects),
                ),
            );
    }
}

/// Height of a character, to place what floats over its head.
pub fn height(kind: ActorKind, is_riding: bool) -> f32 {
    match kind {
        ActorKind::GreatMoth => 78.0,
        ActorKind::Keeper => 40.0,
        ActorKind::Snuffer => 46.0,
        ActorKind::Moth => 37.0,
        _ if is_big(kind) => 72.0,
        _ if is_riding => 52.0,
        ActorKind::Grub => 20.0,
        ActorKind::Leech => 38.0,
        ActorKind::Faceless => 50.0,
        ActorKind::Player => 44.0,
        _ if is_masked(kind) => 44.0,
        _ => 34.0,
    }
}

/// Whose body is drawn. Who wears the face of a player has that of a player,
/// with a mask on it.
pub(crate) fn look(kind: ActorKind, guise: Option<&Guise>) -> ActorKind {
    if guise.is_some() {
        ActorKind::Reflection
    } else {
        kind
    }
}

/// Whether it can hold the weapons of the players: see [`Held`].
fn holds_weapons(kind: ActorKind) -> bool {
    kind == ActorKind::Player || kind == ActorKind::Faceless || is_masked(kind)
}

/// Whether it always looks like a player.
fn is_masked(kind: ActorKind) -> bool {
    matches!(
        kind,
        ActorKind::MaskedArcher
            | ActorKind::MaskedBlade
            | ActorKind::MaskedGuard
            | ActorKind::MaskedHealer
            | ActorKind::MaskedMage
            | ActorKind::Reflection
    )
}

/// Pixels from the middle of a character to its sides.
pub fn half_width(kind: ActorKind, is_riding: bool) -> f32 {
    match kind {
        ActorKind::GreatMoth => 50.0,
        ActorKind::Moth => 14.0,
        _ if is_big(kind) => 39.0,
        _ if is_riding => 16.0,
        ActorKind::Grub | ActorKind::Bloat => 13.0,
        ActorKind::Faceless => 11.0,
        _ => 8.0,
    }
}

/// Whether it is as big as the dragon, and moves like it: a blow does not shake
/// it.
pub fn is_big(kind: ActorKind) -> bool {
    frames::giant(kind).is_some()
}

/// Whether it never touches the ground: no dust under it, and no steps.
pub fn flies(kind: ActorKind) -> bool {
    matches!(kind, ActorKind::Moth | ActorKind::GreatMoth)
}

fn sheet_of(kind: ActorKind) -> Sheet {
    match kind {
        ActorKind::Dragon => Sheet::Dragon,
        _ if is_big(kind) => Sheet::Dungeons,
        _ => Sheet::Characters,
    }
}

/// How to show the face of a character inside a small square.
pub struct Portrait {
    pub sheet: Sheet,
    pub frame: &'static Frame,
    /// Pixels of the interface for each pixel of the picture.
    pub zoom: f32,
    /// Pixel of the frame that goes in the middle of the square.
    pub middle: Vec2,
}

pub fn portrait(kind: ActorKind) -> Portrait {
    let (zoom, face) = match kind {
        ActorKind::Dragon => (1.5, 30.0),
        ActorKind::Player => (3.0, 24.0),
        ActorKind::Goblin => (3.0, 20.0),
        ActorKind::Archer | ActorKind::Shaman => (3.0, 22.0),
        ActorKind::Bloat => (2.0, 16.0),
        ActorKind::Grub => (3.0, 9.0),
        ActorKind::Heart => (1.0, 38.0),
        ActorKind::Leech => (2.0, 28.0),
        ActorKind::MaskedArcher
        | ActorKind::MaskedBlade
        | ActorKind::MaskedGuard
        | ActorKind::MaskedHealer
        | ActorKind::MaskedMage
        | ActorKind::Reflection => (3.0, 24.0),
        ActorKind::Faceless => (3.0, 38.0),
        ActorKind::GreatMoth => (1.5, 62.0),
        ActorKind::Keeper => (3.0, 30.0),
        ActorKind::Moth => (3.0, 26.0),
        ActorKind::Snuffer => (3.0, 18.0),
    };
    // Standing, seen from the front.
    let frame = frame_of(kind, 0, 0);
    Portrait {
        sheet: sheet_of(kind),
        frame,
        zoom,
        middle: Vec2::new(frame.ax.into(), f32::from(frame.ay) - face),
    }
}

/// Eighth of a turn nearest to an angle on the ground.
fn sector(heading: f32) -> usize {
    (heading / FRAC_PI_4).round().rem_euclid(8.0) as usize
}

/// Strip and mirroring for each eighth of a turn, from the ground's X axis.
fn view(sector: usize) -> (usize, bool) {
    const VIEWS: [(usize, bool); 8] = [
        (1, false),
        (0, false),
        (1, true),
        (2, true),
        (3, true),
        (4, false),
        (3, false),
        (2, false),
    ];
    VIEWS[sector % 8]
}

fn frame_of(kind: ActorKind, view: usize, index: usize) -> &'static Frame {
    match frames::body(kind) {
        Some(strip) => &strip[view * VIEW + index],
        None => &frames::giant(kind).unwrap_or(&frames::DRAGON)[view][index],
    }
}
