//! Invitations and parties.

use bevy::{platform::collections::HashSet, prelude::*};
use bevy_replicon::prelude::*;

use super::{
    ChatLine, Invitation, Party, Voice,
    talk::{find, may_talk, members, name, tell, tell_party},
};
use crate::{
    config::{INVITATION_TIME, PARTY_SIZE},
    net::Controller,
};

/// An invitation without an answer yet.
#[derive(Component, Debug)]
pub(super) struct Invited {
    by: Entity,
    left: f32,
}

#[derive(Resource, Default)]
pub(super) struct LastParty(u32);

pub(super) fn invite(world: &mut World, player: Entity, wanted: &str) {
    if !may_talk(world, player) {
        return;
    }
    // Names are unique without looking at capital letters.
    let lower = wanted.trim().to_lowercase();
    let guest = find(world, |other, controller| {
        controller.0.is_some() && other.name.to_lowercase() == lower
    });
    let Some(guest) = guest else {
        tell(world, player, "Nessuno con questo nome sta giocando");
        return;
    };
    let guest_name = name(world, guest);
    let own = world.get::<Party>(player).copied();
    let problem = if guest == player {
        "Non puoi invitare te stesso".to_owned()
    } else if world.get::<Party>(guest).is_some() {
        format!("{guest_name} è già in un gruppo")
    } else if own.is_some_and(|party| members(world, party).len() >= PARTY_SIZE) {
        "Il gruppo è al completo".to_owned()
    } else if world.get::<Invited>(guest).is_some() {
        format!("{guest_name} ha già un invito")
    } else {
        let from = name(world, player);
        world.entity_mut(guest).insert(Invited {
            by: player,
            left: INVITATION_TIME,
        });
        if let Some(client) = world.get::<Controller>(guest).and_then(|it| it.0) {
            world.write_message(ToClients {
                targets: SendTargets::Single(client),
                message: Invitation { from },
            });
        }
        format!("Hai invitato {guest_name}")
    };
    tell(world, player, problem);
}

pub(super) fn answer(world: &mut World, player: Entity, accepts: bool) {
    let Some(invited) = world.entity_mut(player).take::<Invited>() else {
        tell(world, player, "L'invito è scaduto");
        return;
    };
    let host = invited.by;
    let own_name = name(world, player);
    if !accepts {
        tell(world, host, format!("{own_name} ha rifiutato l'invito"));
        return;
    }
    let is_here = world
        .get::<Controller>(host)
        .is_some_and(|controller| controller.0.is_some());
    if !is_here {
        tell(world, player, "Chi ti ha invitato non è più qui");
        return;
    }
    // Both may have entered other parties in the meantime.
    if world.get::<Party>(player).is_some() {
        tell(world, player, "Sei già in un gruppo");
        return;
    }
    let party = match world.get::<Party>(host).copied() {
        Some(party) if members(world, party).len() >= PARTY_SIZE => {
            tell(world, player, "Il gruppo è al completo");
            return;
        }
        Some(party) => party,
        None => {
            let mut last = world.resource_mut::<LastParty>();
            last.0 = last.0.wrapping_add(1);
            let party = Party(last.0);
            world.entity_mut(host).insert(party);
            party
        }
    };
    world.entity_mut(player).insert(party);
    tell_party(world, party, &format!("{own_name} entra nel gruppo"));
}

pub(super) fn leave_party(world: &mut World, player: Entity) {
    let Some(party) = world.entity_mut(player).take::<Party>() else {
        tell(world, player, "Non sei in un gruppo");
        return;
    };
    let text = format!("{} lascia il gruppo", name(world, player));
    tell(world, player, "Hai lasciato il gruppo");
    tell_party(world, party, &text);
}

pub(super) fn expire_invitations(
    mut commands: Commands,
    time: Res<Time>,
    mut invited: Query<(Entity, &mut Invited)>,
) {
    for (entity, mut invited) in &mut invited {
        invited.left -= time.delta_secs();
        if invited.left <= 0.0 {
            commands.entity(entity).remove::<Invited>();
        }
    }
}

/// Nobody is a party alone, also when the others left the world.
pub(super) fn dissolve_parties(
    mut commands: Commands,
    members: Query<(Entity, &Party, &Controller)>,
    mut lines: MessageWriter<ToClients<ChatLine>>,
) {
    let (mut seen, mut shared) = (HashSet::new(), HashSet::new());
    for (_, party, _) in &members {
        if !seen.insert(*party) {
            shared.insert(*party);
        }
    }
    for (entity, party, controller) in &members {
        if shared.contains(party) {
            continue;
        }
        commands.entity(entity).remove::<Party>();
        if let Some(client) = controller.0 {
            lines.write(ToClients {
                targets: SendTargets::Single(client),
                message: ChatLine {
                    voice: Voice::Game,
                    text: "Il gruppo si è sciolto".to_owned(),
                },
            });
        }
    }
}
