//! Keeps the pieces equal to the state of the game.

use bevy::prelude::*;

use super::{
    DeathScreen, DeathTime, DragonBar, DragonReturn, FightText, HealthFill, HealthText,
    NOTICE_TIME, NoticeText, SpellBlock, SpellIcon, SpellShade, SpellSlot, SpellTime, ZoneHint,
    ZoneName,
};
use crate::{
    actors::{
        Position,
        dragon::{Dragon, DragonPhase, DragonState},
        player::Respawning,
    },
    combat::{
        cast::{self, Cooldowns, Refusal},
        damage::{Dead, Health, Shielded},
        fight::InCombat,
        mana::Mana,
        shove::Shove,
        status::{Statuses, id_of},
    },
    config::DRAGON_RESPAWN,
    input::{Aiming, Notice},
    items::inventory::{Inventory, SpellKey},
    online::LocalPlayer,
    render::atlas::{spell_icon, status_icon},
    ui::{EDGE, GOLD, ICON, set_text, shown, statuses::Subjects},
    world::{grid::Map, island::is_in_the_sky},
};

/// Tint of the spells that cost more than the mana left.
const NO_MANA: Color = Color::srgb(0.3, 0.4, 0.85);

pub(super) fn update_health(
    player: Single<&Health, With<LocalPlayer>>,
    subjects: Subjects,
    health: Query<&Health>,
    mut fills: Query<(&HealthFill, &mut Node)>,
    mut text: Single<&mut Text, With<HealthText>>,
) {
    for (fill, mut node) in &mut fills {
        let health = subjects.entity(fill.0).and_then(|id| health.get(id).ok());
        let width = percent(health.map_or(0.0, Health::fraction) * 100.0);
        if node.width != width {
            node.width = width;
        }
    }
    set_text(
        &mut text,
        format!("{:.0} / {:.0}", player.current.ceil(), player.max),
    );
}

pub(super) fn update_fight(
    player: Single<Has<InCombat>, With<LocalPlayer>>,
    mut text: Single<&mut Visibility, With<FightText>>,
) {
    text.set_if_neq(shown(*player));
}

pub(super) fn update_spells(
    aiming: Res<Aiming>,
    player: Single<(&Inventory, &Cooldowns, &Mana, &Statuses, Option<&Shove>), With<LocalPlayer>>,
    mut slots: Query<(&SpellSlot, &mut BorderColor)>,
    mut icons: Query<(&SpellIcon, &mut ImageNode, &mut Visibility), Without<SpellBlock>>,
    mut blocks: Query<(&SpellBlock, &mut ImageNode, &mut Visibility)>,
    mut shades: Query<(&SpellShade, &mut Node)>,
    mut times: Query<(&SpellTime, &mut Text)>,
) {
    let (inventory, cooldowns, mana, statuses, shove) = *player;
    let blocked = SpellKey::ALL.map(|key| {
        let spell = inventory.spell(key)?;
        let refusal = cast::check(spell, cooldowns, Some(mana), statuses, shove).err()?;
        let status = statuses.iter().find(|status| match refusal {
            Refusal::Stunned => status.def.stun,
            Refusal::Silenced => status.def.silence,
            Refusal::Rooted => status.def.root,
            _ => false,
        })?;
        id_of(status.def)
    });
    for (slot, mut border) in &mut slots {
        let spell = inventory.spell(slot.0);
        let is_aimed = spell.is_some() && spell == aiming.0;
        border.set_if_neq(BorderColor::all(if is_aimed { GOLD } else { EDGE }));
    }
    for (icon, mut image, mut visibility) in &mut icons {
        let spell = inventory.spell(icon.0);
        visibility.set_if_neq(shown(spell.is_some()));
        let rect = spell.map(|spell| spell_icon(spell).rect());
        if rect.is_some() && image.rect != rect {
            image.rect = rect;
        }
        let color = if blocked[icon.0 as usize].is_some() {
            Color::srgb(0.28, 0.28, 0.28)
        } else if spell.is_some_and(|spell| !mana.affords(spell)) {
            NO_MANA
        } else {
            Color::WHITE
        };
        if image.color != color {
            image.color = color;
        }
    }
    for (block, mut image, mut visibility) in &mut blocks {
        let reason = blocked[block.0 as usize];
        visibility.set_if_neq(shown(reason.is_some()));
        let rect = reason.map(|id| status_icon(id).rect());
        if image.rect != rect {
            image.rect = rect;
        }
    }
    let left = |key: SpellKey| {
        inventory.spell(key).map_or((0.0, 0.0), |spell| {
            let seconds = cooldowns.remaining(spell);
            (seconds, seconds / spell.def().cooldown)
        })
    };
    for (shade, mut node) in &mut shades {
        let height = px((left(shade.0).1 * ICON).ceil());
        if node.height != height {
            node.height = height;
        }
    }
    for (time, mut text) in &mut times {
        let (seconds, _) = left(time.0);
        let value = match seconds {
            0.0 => String::new(),
            s if s < 1.0 => format!("{s:.1}").replace('.', ","),
            s => format!("{:.0}", s.ceil()),
        };
        set_text(&mut text, value);
    }
}

pub(super) fn update_dragon(
    state: Res<DragonState>,
    fighting: Query<(), (With<Dragon>, Without<Shielded>, Without<Dead>)>,
    player: Single<&Position, With<LocalPlayer>>,
    mut bar: Single<&mut Visibility, With<DragonBar>>,
    mut text: Single<&mut Text, With<DragonReturn>>,
) {
    // The points of the battle are shown in the same place.
    let is_above = is_in_the_sky(player.0);
    bar.set_if_neq(shown(!fighting.is_empty() && !is_above));
    let value = match state.phase {
        DragonPhase::Alive | DragonPhase::Dying => String::new(),
        _ if is_above => String::new(),
        DragonPhase::Gone | DragonPhase::Warning => {
            let left = (DRAGON_RESPAWN - state.since_death).max(0.0).ceil();
            format!("La cassa è aperta. Il drago torna tra {left:.0} s")
        }
    };
    set_text(&mut text, value);
}

pub(super) fn update_zone(
    map: Res<Map>,
    player: Single<&Position, With<LocalPlayer>>,
    mut text: Single<&mut Text, With<ZoneName>>,
    mut hint: Single<&mut Node, With<ZoneHint>>,
) {
    let is_arrived = map.arena.contains(player.0);
    let is_above = is_in_the_sky(player.0);
    let display = if is_arrived || is_above {
        Display::None
    } else {
        Display::Flex
    };
    if hint.display != display {
        hint.display = display;
    }
    let name = if is_arrived {
        "Tana di Vharok"
    } else if is_above {
        "Isola dei Venti"
    } else {
        map.tile_at(player.0).map_or("", |tile| tile.zone().name())
    };
    set_text(&mut text, name.to_owned());
}

pub(super) fn update_notice(
    time: Res<Time>,
    mut notices: MessageReader<Notice>,
    notice: Single<(&mut NoticeText, &mut Text)>,
) {
    let (mut notice, mut text) = notice.into_inner();
    if let Some(Notice(value)) = notices.read().last() {
        notice.0 = NOTICE_TIME;
        set_text(&mut text, (*value).to_owned());
    } else if notice.0 > 0.0 {
        notice.0 -= time.delta_secs();
        if notice.0 <= 0.0 {
            set_text(&mut text, String::new());
        }
    }
}

pub(super) fn update_death(
    player: Single<Option<&Respawning>, With<LocalPlayer>>,
    mut screen: Single<&mut Visibility, With<DeathScreen>>,
    mut text: Single<&mut Text, With<DeathTime>>,
) {
    screen.set_if_neq(shown(player.is_some()));
    if let Some(waiting) = *player {
        let left = waiting.0.max(0.0).ceil();
        set_text(&mut text, format!("Ti risvegli tra {left:.0}"));
    }
}
