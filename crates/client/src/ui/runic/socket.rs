//! Rune socketing confirmation and command dispatch.

use bevy::prelude::*;

use super::rune_name;
use crate::{
    actors::player::PlayerCommand,
    combat::fight::InCombat,
    input::Notice,
    items::{
        catalog::{ItemId, NpcId, NpcService, Rune, Slot},
        chest::Chest,
        crafting::AtCrafter,
        durability::RUNE_BREAKS,
        inventory::{Inventory, Place},
    },
    online::LocalPlayer,
    render::atlas::{Atlas, Sheet, rune_color, rune_icon},
    state::AppState,
    ui::{GOLD, INK, MUTED, SLOT, TEXT, inventory::InventoryWindow, label, panel, text_button},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SocketMode {
    FirstSocket,
    Replace,
}

fn socket_mode(
    weapon: ItemId,
    current: Option<Rune>,
    offered: ItemId,
    at_oreste: bool,
    in_combat: bool,
) -> Option<SocketMode> {
    Rune::from_item(offered)?;
    if !weapon.is_runic() {
        return None;
    }
    match (current, at_oreste, in_combat) {
        (None, _, false) => Some(SocketMode::FirstSocket),
        (Some(_), true, false) if cfg!(debug_assertions) => Some(SocketMode::Replace),
        _ => None,
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct SocketPlan {
    weapon: Place,
    rune: Place,
    rune_id: ItemId,
    mode: SocketMode,
}

#[derive(Resource, Default)]
pub(super) struct SocketDialog {
    pending: Option<SocketPlan>,
    dismissed: Option<(Place, ItemId)>,
}

#[derive(Component)]
pub(super) struct SocketRoot;

pub(super) fn reset(mut dialog: ResMut<SocketDialog>) {
    *dialog = SocketDialog::default();
}

pub(super) fn update_dialog(
    keys: Res<ButtonInput<KeyCode>>,
    window: Res<InventoryWindow>,
    player: Single<(&Inventory, Has<InCombat>, Option<&AtCrafter>), With<LocalPlayer>>,
    mut dialog: ResMut<SocketDialog>,
    mut notices: MessageWriter<Notice>,
) {
    if keys.just_pressed(KeyCode::Escape) && dialog.pending.is_some() {
        dialog.dismissed = dialog.pending.map(|plan| (plan.rune, plan.rune_id));
        dialog.pending = None;
        return;
    }
    if dialog.pending.is_some() || !window.is_open {
        if !window.is_open {
            dialog.dismissed = None;
        }
        return;
    }
    if dialog
        .dismissed
        .is_some_and(|(place, _)| window.selected != Some(place))
    {
        dialog.dismissed = None;
    }
    let (inventory, in_combat, at_crafter) = *player;
    let Some(Place::Bag(rune_slot)) = window.selected else {
        return;
    };
    let Some(rune_item) = inventory.get(Place::Bag(rune_slot), &Chest::default()) else {
        return;
    };
    let rune_place = Place::Bag(rune_slot);
    if dialog.dismissed == Some((rune_place, rune_item.id)) {
        return;
    }
    if dialog.dismissed.is_some() {
        dialog.dismissed = None;
    }
    let Some(_rune) = Rune::from_item(rune_item.id) else {
        return;
    };
    let at_oreste = at_crafter.is_some_and(|at| at.0 == NpcId::FreeCrafter);
    let weapon = Place::Equipped(Slot::Weapon);
    let Some(item) = inventory.get(weapon, &Chest::default()) else {
        return;
    };
    let Some(mode) = socket_mode(item.id, item.rune, rune_item.id, at_oreste, in_combat) else {
        let is_at_keeper =
            at_crafter.is_some_and(|at| at.0.def().service == Some(NpcService::ChangesRunes));
        if item.id.is_runic() && item.rune.is_some() && !is_at_keeper {
            notices.write(Notice("L'arma ha già una runa: per cambiarla serve Selce"));
            dialog.dismissed = Some((rune_place, rune_item.id));
        }
        return;
    };
    // The rules refuse it: say why instead of asking to confirm.
    if item.durability < RUNE_BREAKS {
        notices.write(Notice(
            "Arma troppo consumata: riparala prima di metterci una runa",
        ));
        dialog.dismissed = Some((rune_place, rune_item.id));
        return;
    }
    dialog.pending = Some(SocketPlan {
        weapon,
        rune: rune_place,
        rune_id: rune_item.id,
        mode,
    });
}

pub(super) fn rebuild_dialog(
    mut commands: Commands,
    atlas: Res<Atlas>,
    dialog: Res<SocketDialog>,
    inventory: Single<&Inventory, With<LocalPlayer>>,
    current: Query<Entity, With<SocketRoot>>,
) {
    if !dialog.is_changed() {
        return;
    }
    for entity in &current {
        commands.entity(entity).despawn();
    }
    let Some(plan) = dialog.pending else {
        return;
    };
    let Some(weapon) = inventory.get(plan.weapon, &Chest::default()) else {
        return;
    };
    let Some(rune_item) = inventory.get(plan.rune, &Chest::default()) else {
        return;
    };
    let Some(rune) = Rune::from_item(rune_item.id) else {
        return;
    };
    commands
        .spawn((
            SocketRoot,
            Node {
                position_type: PositionType::Absolute,
                width: percent(100),
                height: percent(100),
                align_items: AlignItems::Center,
                justify_content: JustifyContent::Center,
                ..default()
            },
            BackgroundColor(INK.with_alpha(0.52)),
            GlobalZIndex(30),
            DespawnOnExit(AppState::Playing),
        ))
        .with_children(|root| {
            root.spawn(panel(Node {
                width: px(420),
                align_items: AlignItems::Center,
                ..default()
            }))
            .with_children(|card| {
                let rune_name = rune_name(rune);
                let title = match plan.mode {
                    SocketMode::FirstSocket => "Conferma incastonatura",
                    SocketMode::Replace => "Conferma sostituzione",
                };
                card.spawn(label(atlas.as_ref(), title, 30.0, GOLD));
                card.spawn((
                    Node {
                        align_items: AlignItems::Center,
                        column_gap: px(10),
                        ..default()
                    },
                    Pickable::IGNORE,
                    children![
                        (
                            Node {
                                width: px(48),
                                height: px(48),
                                ..default()
                            },
                            atlas.picture(Sheet::Runes, rune_icon(rune))
                        ),
                        label(
                            atlas.as_ref(),
                            format!("{rune_name} → {}", weapon.def().name),
                            22.0,
                            TEXT
                        )
                    ],
                ));
                let consequence = match plan.mode {
                    SocketMode::FirstSocket => {
                        "La runa resterà legata all'arma. Non potrai rimuoverla."
                    }
                    SocketMode::Replace => match weapon.rune {
                        Some(old) if old == rune => {
                            "La runa attuale verrà distrutta e sostituita con una nuova."
                        }
                        Some(old) => match old {
                            Rune::Fire => "Fire verrà distrutta irreversibilmente e sostituita.",
                            Rune::Stone => "Pietra verrà distrutta irreversibilmente e sostituita.",
                            Rune::Holy => "Holy verrà distrutta irreversibilmente e sostituita.",
                        },
                        None => "Nessuna runa da sostituire.",
                    },
                };
                card.spawn(label(atlas.as_ref(), consequence, 19.0, MUTED));
                card.spawn(Node {
                    flex_direction: FlexDirection::Row,
                    column_gap: px(8),
                    ..default()
                })
                .with_children(|buttons| {
                    text_button(buttons, &atlas, "Annulla", SLOT).observe(
                        |_: On<PointerClick>, mut dialog: ResMut<SocketDialog>| {
                            dialog.dismissed = dialog.pending.map(|plan| (plan.rune, plan.rune_id));
                            dialog.pending = None;
                        },
                    );
                    text_button(
                        buttons,
                        &atlas,
                        "Conferma",
                        rune_color(rune).with_alpha(0.8),
                    )
                    .observe(
                        move |_: On<PointerClick>,
                              mut dialog: ResMut<SocketDialog>,
                              mut orders: MessageWriter<PlayerCommand>| {
                            if let Some(plan) = dialog.pending.take() {
                                dialog.dismissed = Some((plan.rune, plan.rune_id));
                                orders.write(match plan.mode {
                                    SocketMode::FirstSocket => PlayerCommand::SocketRune {
                                        weapon: plan.weapon,
                                        rune: plan.rune,
                                    },
                                    SocketMode::Replace => PlayerCommand::ReplaceRune {
                                        weapon: plan.weapon,
                                        rune: plan.rune,
                                    },
                                });
                            }
                        },
                    );
                });
            });
        });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runic_weapon() -> ItemId {
        ItemId::ALL.into_iter().find(|id| id.is_runic()).unwrap()
    }

    #[test]
    fn first_socket_requires_a_rune_weapon_and_no_combat() {
        let weapon = runic_weapon();
        assert_eq!(
            socket_mode(weapon, None, Rune::Fire.item(), false, false),
            Some(SocketMode::FirstSocket)
        );
        assert_eq!(
            socket_mode(weapon, None, Rune::Fire.item(), false, true),
            None
        );
        assert_eq!(
            socket_mode(ItemId::WoodenSword, None, Rune::Fire.item(), false, false),
            None
        );
    }

    #[test]
    fn replacement_is_only_offered_at_oreste() {
        let weapon = runic_weapon();
        assert_eq!(
            socket_mode(weapon, Some(Rune::Stone), Rune::Holy.item(), false, false),
            None
        );
        assert_eq!(
            socket_mode(weapon, Some(Rune::Stone), Rune::Holy.item(), true, false),
            cfg!(debug_assertions).then_some(SocketMode::Replace)
        );
        assert_eq!(
            socket_mode(weapon, Some(Rune::Stone), Rune::Holy.item(), true, true),
            None
        );
    }

    #[test]
    fn ordinary_inventory_items_cannot_be_socketed_as_runes() {
        let ordinary = ItemId::ALL
            .into_iter()
            .find(|id| !id.is_runic() && Rune::from_item(*id).is_none())
            .unwrap();
        assert_eq!(
            socket_mode(runic_weapon(), None, ordinary, false, false),
            None
        );
    }
}
