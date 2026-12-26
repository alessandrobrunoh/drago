//! What the player reads while fighting: health, spells, statuses and dragon.

mod layout;
mod update;

use bevy::prelude::*;

use crate::{items::inventory::SpellKey, render::DrawSet, state::AppState, ui::statuses::Subject};
use layout::spawn_hud;
use update::{
    update_call, update_death, update_dragon, update_fight, update_health, update_mount,
    update_notice, update_spells, update_zone,
};

const NOTICE_TIME: f32 = 1.6;
/// Longer: nobody was waiting for it.
const NEWS_TIME: f32 = 3.0;

#[derive(Component)]
struct HealthFill(Subject);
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
struct DragonBar;
#[derive(Component)]
struct DragonName;
/// What there is to know when the bar is not there: when the dragon comes back,
/// or how a dungeon is going.
#[derive(Component)]
struct DragonReturn;
#[derive(Component)]
struct ZoneName;
/// Where to go, or that nothing can happen here; useless once arrived.
#[derive(Component)]
struct ZoneHint;
/// Shown while spells and equipment cannot change.
#[derive(Component)]
struct FightText;
#[derive(Component)]
struct NoticeText(f32);
#[derive(Component)]
struct DeathScreen;
#[derive(Component)]
struct DeathTime;
/// Where what the player carried is now.
#[derive(Component)]
struct DeathLoss;

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_hud)
            .add_systems(
                Update,
                (
                    update_health,
                    update_fight,
                    update_spells,
                    update_mount,
                    update_call,
                    update_dragon,
                    update_zone,
                    update_notice,
                    update_death,
                )
                    .after(DrawSet::Input)
                    .run_if(in_state(AppState::Playing)),
            );
    }
}
