//! What the player reads while fighting: health, spells, statuses and dragon.

mod consumables;
mod layout;
mod tips;
mod update;
mod wear;

use bevy::prelude::*;

use crate::{
    combat::spells::SpellId, items::inventory::SpellKey, render::DrawSet, state::AppState,
    ui::statuses::Subject,
};
use layout::spawn_hud;
use update::{
    flash_ready, update_bag, update_call, update_danger, update_dragon, update_fight,
    update_health, update_mount, update_notice, update_runic_spells, update_spells, update_zone,
};

const NOTICE_TIME: f32 = 1.6;
/// Longer: nobody was waiting for it.
const NEWS_TIME: f32 = 3.0;

/// The ring of a slot that has no colour of its own.
const RING: Color = Color::srgb_u8(112, 124, 232);

#[derive(Component)]
struct HealthFill(Subject);
/// The lines that cut the bar in equal parts.
#[derive(Component)]
struct HealthNotches(Subject);
#[derive(Component)]
struct HealthText;
#[derive(Component)]
struct SpellBlock(SpellKey);

#[derive(Component)]
struct SpellSlot(SpellKey);
#[derive(Component)]
struct SpellIcon(SpellKey);
#[derive(Component)]
struct SpellShade(SpellKey);
#[derive(Component)]
struct SpellTime(SpellKey);
/// The rune in the corner of the spells that change with it.
#[derive(Component)]
struct SpellRune(SpellKey);
/// Over the icon of a spell that stays on until it is turned off.
#[derive(Component)]
struct SpellGlow(SpellKey);
/// How many times a spell can be used again before it has to wait, and the time
/// left to do it.
#[derive(Component)]
struct SpellCasts(SpellKey);
#[derive(Component)]
struct SpellWindow(SpellKey);
/// Lights up for a moment when the spell is ready again.
#[derive(Component)]
struct SpellFlash {
    key: SpellKey,
    /// The spell of the frame before, and whether it was still to wait for.
    last: Option<(SpellId, bool)>,
    left: f32,
}
/// One of the red bands around the screen of who is about to fall.
#[derive(Component)]
struct DangerBand;

#[derive(Component)]
struct MountSlot;
#[derive(Component)]
struct MountIcon;
#[derive(Component)]
struct MountShade;
#[derive(Component)]
struct MountTime;
/// What the key does in the saddle.
#[derive(Component)]
struct MountHint;
#[derive(Component)]
struct CallBar;
#[derive(Component)]
struct CallFill;
#[derive(Component)]
struct CallText;

/// The bosses of the dungeons use it too.
#[derive(Component)]
pub(super) struct DragonBar;
#[derive(Component)]
struct DragonName;
/// What there is to know when the bar is not there: when the dragon comes back,
/// or how a dungeon is going.
#[derive(Component)]
pub(super) struct DragonReturn;
#[derive(Component)]
struct ZoneName;
/// Where to go, or that nothing can happen here; useless once arrived.
#[derive(Component)]
struct ZoneHint;
/// How many places of the bag are taken.
#[derive(Component)]
struct BagText;
/// Shown while spells and equipment cannot change.
#[derive(Component)]
struct FightText;
#[derive(Component)]
struct NoticeText(f32);
pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), (spawn_hud, wear::spawn_wear))
            .add_systems(
                Update,
                wear::update_wear
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                Update,
                (
                    consumables::update,
                    consumables::update_tip.after(tips::update_tip),
                )
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            )
            .add_systems(
                Update,
                (
                    (update_danger, flash_ready, tips::update_tip),
                    update_health,
                    update_fight,
                    (update_spells, update_runic_spells),
                    update_mount,
                    update_call,
                    update_dragon,
                    update_zone,
                    update_bag,
                    update_notice,
                )
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}
