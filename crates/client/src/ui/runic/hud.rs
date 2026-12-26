//! Small rune indicator for the equipped runic weapon.

use bevy::prelude::*;

use crate::{
    items::{catalog::Rune, inventory::Inventory},
    online::LocalPlayer,
    render::atlas::{Atlas, Sheet, rune_color, rune_icon},
    state::AppState,
    ui::{EDGE, INK, shown},
};

#[derive(Component)]
struct RuneHud;

pub(super) fn spawn(mut commands: Commands, atlas: Res<Atlas>) {
    commands.spawn((
        RuneHud,
        Node {
            position_type: PositionType::Absolute,
            left: percent(50),
            bottom: px(106),
            width: px(40),
            height: px(40),
            border: px(2).all(),
            ..default()
        },
        BackgroundColor(INK.with_alpha(0.88)),
        BorderColor::all(EDGE),
        atlas.picture(Sheet::Runes, rune_icon(Rune::Fire)),
        Visibility::Hidden,
        GlobalZIndex(3),
        DespawnOnExit(AppState::Playing),
    ));
}

pub(super) fn update(
    player: Single<&Inventory, With<LocalPlayer>>,
    mut badges: Query<(&mut ImageNode, &mut BorderColor, &mut Visibility), With<RuneHud>>,
) {
    let rune = player
        .weapon_item()
        .filter(|weapon| weapon.id.is_runic())
        .and_then(|weapon| weapon.rune);
    let Ok((mut image, mut border, mut visibility)) = badges.single_mut() else {
        return;
    };
    visibility.set_if_neq(shown(rune.is_some()));
    if let Some(rune) = rune {
        let rect = rune_icon(rune).rect();
        if image.rect != Some(rect) {
            image.rect = Some(rect);
        }
        border.set_if_neq(BorderColor::all(rune_color(rune)));
    }
}
