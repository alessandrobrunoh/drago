//! Shared wiring for the rune socketing, and how a rune looks in every window.

mod socket;

use bevy::prelude::*;

use super::{RED, TEXT};
use crate::{
    combat::spells::SpellId,
    items::{
        catalog::{ItemId, Rune},
        inventory::Item,
    },
    render::{
        DrawSet,
        atlas::{
            Atlas, Frame, Sheet, broken_rune_icon, item_icon, rune_color, rune_icon, rune_seal,
            takes_rune,
        },
    },
    state::AppState,
};

pub(super) fn rune_name(rune: Rune) -> &'static str {
    match rune {
        Rune::Fire => "Fire",
        Rune::Stone => "Pietra",
        Rune::Holy => "Holy",
        Rune::Arcane => "Arcana",
    }
}

pub(super) fn rune_role(rune: Rune) -> &'static str {
    match rune {
        Rune::Fire => "Danno",
        Rune::Stone => "Tank e controllo",
        Rune::Holy => "Cura",
        Rune::Arcane => "Support",
    }
}

/// The rune of a runic weapon, as everybody sees it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Socket {
    pub(super) rune: Option<Rune>,
    pub(super) is_broken: bool,
}

impl Socket {
    /// Missing for what cannot take a rune.
    pub(super) fn of(item: Item) -> Option<Self> {
        item.id.is_runic().then_some(Self {
            rune: item.rune,
            is_broken: item.rune_broken,
        })
    }

    /// The one that works. A broken rune does nothing.
    pub(super) fn active(self) -> Option<Rune> {
        self.rune.filter(|_| !self.is_broken)
    }

    pub(super) fn text(self) -> String {
        match self.rune {
            Some(_) if self.is_broken => "Runa distrutta".to_owned(),
            Some(rune) => format!("{}: {}", rune_name(rune), rune_role(rune)),
            None => "Senza runa".to_owned(),
        }
    }

    pub(super) fn color(self) -> Color {
        match self.rune {
            // Light enough for the red ribbon.
            Some(_) if self.is_broken => RED.lighter(0.35),
            Some(rune) => rune_color(rune),
            None => TEXT,
        }
    }
}

fn square(size: f32) -> Node {
    Node {
        width: px(size),
        height: px(size),
        flex_shrink: 0.0,
        ..default()
    }
}

fn rune_frame(rune: Rune, is_broken: bool) -> &'static Frame {
    if is_broken {
        broken_rune_icon(rune)
    } else {
        rune_icon(rune)
    }
}

/// The rune alone. It has its own outline, so it needs no box.
pub(super) fn rune_picture(atlas: &Atlas, rune: Rune, is_broken: bool, size: f32) -> impl Bundle {
    (
        square(size),
        atlas.picture(Sheet::Runes, rune_frame(rune, is_broken)),
        Pickable::IGNORE,
    )
}

/// The rune on the top right corner of a weapon or of one of its spells.
pub(super) fn rune_badge(atlas: &Atlas, rune: Rune, is_broken: bool, size: f32) -> impl Bundle {
    let frame = rune_frame(rune, is_broken);
    let corner = Node {
        position_type: PositionType::Absolute,
        top: px(0),
        right: px(0),
        ..square(size)
    };
    (corner, atlas.picture(Sheet::Runes, frame), Pickable::IGNORE)
}

/// A runic weapon on the seal of its rune.
pub(super) fn on_seal(
    parent: &mut ChildSpawnerCommands,
    atlas: &Atlas,
    weapon: ItemId,
    socket: Socket,
    size: f32,
) {
    let seal = rune_seal(socket.rune, socket.is_broken);
    parent
        .spawn((
            Node {
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..square(size)
            },
            atlas.picture(Sheet::Runes, seal),
            Pickable::IGNORE,
        ))
        .with_child((
            square((size * 0.56).round()),
            atlas.picture(Sheet::Effects, item_icon(weapon)),
            Pickable::IGNORE,
        ));
}

/// The rune that shows on a spell: only those of the weapon change with it.
pub(super) fn rune_on(spell: SpellId, rune: Option<Rune>) -> Option<Rune> {
    rune.filter(|_| takes_rune(spell))
}

pub struct RunicUiPlugin;

impl Plugin for RunicUiPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<socket::SocketDialog>()
            .add_systems(
                Update,
                (socket::update_dialog, socket::rebuild_dialog)
                    .chain()
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(OnExit(AppState::Playing), socket::reset);
    }
}
