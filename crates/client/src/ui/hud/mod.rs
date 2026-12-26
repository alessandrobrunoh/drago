//! What the player reads while fighting: health, spells, statuses and dragon.
//! Nothing here reacts to the mouse.

mod layout;
mod update;

use bevy::prelude::*;

use crate::{items::inventory::SpellKey, render::DrawSet, state::AppState};
use layout::spawn_hud;
use update::{
    update_call, update_death, update_dragon, update_fight, update_health, update_mount,
    update_notice, update_spells, update_statuses, update_zone,
};

const NOTICE_TIME: f32 = 1.6;

#[derive(Component, Clone, Copy, PartialEq, Eq)]
enum Owner {
    Player,
    Dragon,
}

#[derive(Component)]
struct HealthFill(Owner);
#[derive(Component)]
struct HealthText;
#[derive(Component)]
struct Chip {
    owner: Owner,
    index: usize,
}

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

#[derive(Component)]
struct DragonBar;
#[derive(Component)]
struct DragonReturn;
#[derive(Component)]
struct ZoneName;
/// Where to go; useless once arrived.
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

pub struct HudPlugin;

impl Plugin for HudPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppState::Playing), spawn_hud)
            .add_systems(
                Update,
                (
                    update_health,
                    update_fight,
                    update_statuses,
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
