//! Guilds: who may do what, what a changed program cannot do, and the journeys of
//! the design.

mod common;

use bevy::prelude::*;
use bevy_replicon::prelude::*;
use common::{Game, START};
use drago_rules::{
    actors::{Allegiance, Stance, side_of},
    combat::definition::Side,
    config::{
        GUILD_ABSENCE, GUILD_LOG_JOIN, GUILD_LOG_TIME, GUILD_MEMBERS, GUILD_PRICE, GUILD_ROLES,
    },
    gold::{Gold, GoldReason, Ledger},
    guilds::{
        Access, Deed, GuildChanges, GuildCommand, GuildId, GuildMember, GuildNews, GuildRefusal,
        GuildTag, GuildView, Guilds, LogEvent, OwnGuild, Permission, Permissions, Role, RoleId,
        is_guild_name, permit,
    },
    items::{catalog::ItemId, inventory::Item, tabs::TabId},
    market::now,
    net::Controller,
    siege::{Side as SiegeSide, SideId, SideRank},
    social::{Channel, ChatLine, SocialCommand, Voice},
};

const ANNA: u64 = 1;
const BRUNO: u64 = 2;
const CARLA: u64 = 3;
const DARIO: u64 = 4;
const OUTSIDER: u64 = 9;

/// Everything that the server told, and to whom.
#[derive(Resource, Default)]
struct Heard {
    news: Vec<ToClients<GuildNews>>,
    lines: Vec<ToClients<ChatLine>>,
}

fn start() -> Game {
    let mut game = Game::new();
    game.app.init_resource::<Heard>().add_systems(
        // Later they are already on their way, and gone from here.
        Update,
        |mut news: MessageReader<ToClients<GuildNews>>,
         mut lines: MessageReader<ToClients<ChatLine>>,
         mut heard: ResMut<Heard>| {
            heard.news.extend(news.read().cloned());
            heard.lines.extend(lines.read().cloned());
        },
    );
    game
}

fn person(game: &mut Game, id: u64) -> Entity {
    let guest = game.guest(id, START + Vec2::Y * id as f32);
    game.set(guest, Gold(GUILD_PRICE));
    game.steps(2);
    guest
}

fn ask(game: &mut Game, player: Entity, message: GuildCommand) {
    let client_id = game.get::<Controller>(player).0.expect("someone plays");
    game.app
        .world_mut()
        .write_message(FromClient { client_id, message });
    game.steps(2);
}

fn heard_by(game: &Game, player: Entity) -> (Vec<GuildNews>, Vec<String>) {
    let client = game.get::<Controller>(player).0.expect("someone plays");
    let is_theirs =
        |targets: &SendTargets| matches!(targets, SendTargets::Single(to) if *to == client);
    let heard = game.resource::<Heard>();
    let news = heard.news.iter().filter(|it| is_theirs(&it.targets));
    let lines = heard.lines.iter().filter(|it| is_theirs(&it.targets));
    (
        news.map(|it| it.message.clone()).collect(),
        lines.map(|it| it.message.text.clone()).collect(),
    )
}

fn forget(game: &mut Game) {
    *game.resource_mut::<Heard>() = Heard::default();
}

/// The answer to the last request.
fn answer(game: &Game, player: Entity) -> Result<String, String> {
    let answers = heard_by(game, player).0.into_iter().rev();
    answers
        .filter_map(|news| match news {
            GuildNews::Answer(answer) => Some(answer),
            _ => None,
        })
        .next()
        .expect("an answer")
}

fn refused(refusal: GuildRefusal) -> Result<String, String> {
    Err(refusal.message().to_owned())
}

fn found(game: &mut Game, leader: Entity) -> GuildId {
    let create = GuildCommand::Create {
        name: "Lupi di Brina".to_owned(),
        color: 6,
        emblem: ItemId::RunicSabre,
    };
    ask(game, leader, create);
    let guilds = game.resource::<Guilds>();
    guilds.iter().next().expect("a guild").id
}

/// Puts a person in the guild without the invitation.
fn enrol(game: &mut Game, guild: GuildId, id: u64, role: RoleId, joined: u64) {
    let mut guilds = game.resource_mut::<Guilds>();
    let member = GuildMember::new(id, format!("Ospite {id}"), role, joined);
    guilds
        .change(guild, |guild| {
            guild.join(member, "Ospite 1")?;
            let last = guild.members.last_mut().expect("just joined");
            last.role = role;
            last.last_seen = now();
            Ok(())
        })
        .expect("there is room");
    game.steps(2);
}

fn role_of(game: &Game, guild: GuildId, person: u64) -> Option<RoleId> {
    game.resource::<Guilds>().get(guild)?.role_of(person)
}

fn view(game: &mut Game, guild: GuildId, person: u64) -> GuildView {
    let guild = game.resource::<Guilds>().get(guild).expect("a guild");
    GuildView::of(guild, person, |_| true).expect("a member")
}

/// Anna leads, Bruno is an officer, Carla and Dario are recruits.
struct Pack {
    game: Game,
    guild: GuildId,
    anna: Entity,
    bruno: Entity,
    carla: Entity,
}

fn pack() -> Pack {
    let mut game = start();
    let anna = person(&mut game, ANNA);
    let bruno = person(&mut game, BRUNO);
    let carla = person(&mut game, CARLA);
    let guild = found(&mut game, anna);
    enrol(&mut game, guild, BRUNO, RoleId::OFFICER, 10);
    enrol(&mut game, guild, CARLA, RoleId::RECRUIT, 20);
    enrol(&mut game, guild, DARIO, RoleId::RECRUIT, 30);
    forget(&mut game);
    Pack {
        game,
        guild,
        anna,
        bruno,
        carla,
    }
}

#[test]
fn members_can_fund_the_treasury_but_cannot_all_withdraw() {
    let Pack {
        mut game,
        guild,
        anna,
        carla,
        ..
    } = pack();
    game.set(anna, Gold(100));
    game.set(carla, Gold(100));
    ask(&mut game, carla, GuildCommand::DepositGold { amount: 40 });
    assert_eq!(game.get::<Gold>(carla), Gold(60));
    assert_eq!(view(&mut game, guild, CARLA).treasury, 40);

    ask(&mut game, carla, GuildCommand::WithdrawGold { amount: 40 });
    assert_eq!(answer(&game, carla), refused(GuildRefusal::NotAllowed));
    ask(&mut game, anna, GuildCommand::WithdrawGold { amount: 41 });
    assert_eq!(answer(&game, anna), refused(GuildRefusal::NoTreasuryGold));
    assert_eq!(game.get::<Gold>(anna), Gold(100));
    assert_eq!(view(&mut game, guild, ANNA).treasury, 40);

    ask(&mut game, anna, GuildCommand::WithdrawGold { amount: 25 });
    assert_eq!(game.get::<Gold>(anna), Gold(125));
    assert_eq!(view(&mut game, guild, CARLA).treasury, 15);
}

fn roles_with(permissions: Permissions) -> Vec<Role> {
    let role = |id, permissions| Role {
        id: RoleId(id),
        name: format!("R{id}"),
        color: 0,
        permissions,
    };
    vec![
        role(0, Permissions::all()),
        role(2, permissions),
        role(3, permissions),
        role(4, permissions),
        role(1, permissions),
    ]
}

#[test]
fn the_four_rules_hold_for_every_rank_and_permission() {
    for set in 0..=Permissions::all().0 {
        let held = Permissions(set);
        let roles = roles_with(held);
        for (rank, actor) in roles.iter().enumerate() {
            let leads = actor.id == RoleId::LEADER;
            let has = |permission| leads || held.has(permission);
            let may = |deed| permit(&roles, actor.id, deed).is_ok();

            assert_eq!(may(Deed::Invite), has(Permission::Invite));
            assert_eq!(may(Deed::ReadLog), has(Permission::ReadLog));
            assert_eq!(may(Deed::WriteMessage), has(Permission::WriteMessage));
            assert_eq!(may(Deed::BuyTabs), has(Permission::BuyTabs));
            assert_eq!(may(Deed::ManageTabs), has(Permission::ManageTabs));
            assert_eq!(may(Deed::Lead), leads);
            let adds = has(Permission::ManageRoles) && rank < roles.len() - 1;
            assert_eq!(may(Deed::AddRole), adds);

            for (other_rank, other) in roles.iter().enumerate() {
                let is_below = rank < other_rank;
                let role = other.id;
                for is_self in [false, true] {
                    let expels = may(Deed::Expel { role, is_self });
                    assert_eq!(expels, !is_self && is_below && has(Permission::Expel));
                    for (to_rank, to) in roles.iter().enumerate() {
                        let gives = may(Deed::Assign {
                            from: role,
                            to: to.id,
                            is_self,
                        });
                        let may_assign = has(Permission::AssignRoles);
                        let expected = !is_self && is_below && rank < to_rank && may_assign;
                        assert_eq!(gives, expected);
                    }
                }
                let manages = has(Permission::ManageRoles) && is_below;
                let removes = may(Deed::RemoveRole { role });
                assert_eq!(removes, manages && role != RoleId::RECRUIT);
                for permission in Permission::ALL {
                    let changed = Permissions::NONE.with(permission);
                    let edits = may(Deed::EditRole { role, changed });
                    assert_eq!(edits, manages && has(permission));
                }
                for up in [false, true] {
                    let to = if up {
                        other_rank.checked_sub(1)
                    } else {
                        Some(other_rank + 1)
                    };
                    // Both roles below, and neither the recruit.
                    let fits = to.is_some_and(|to| to > rank && to < roles.len() - 1);
                    let moves = may(Deed::MoveRole { role, up });
                    assert_eq!(moves, manages && role != RoleId::RECRUIT && fits);
                }
                for new in [Access::NONE, Access::SEE, Access::PUT, Access::ALL] {
                    let sets = may(Deed::SetAccess {
                        role,
                        own: Access::PUT,
                        old: Access::SEE,
                        new,
                    });
                    let is_held = leads || new.take == Access::SEE.take;
                    let expected = has(Permission::ManageTabs) && is_below && is_held;
                    assert_eq!(sets, expected, "{new:?}");
                }
            }
        }
    }
}

#[test]
fn a_new_guild_costs_gold_and_has_three_roles_and_a_tab() {
    let mut game = start();
    let anna = person(&mut game, ANNA);
    game.set(anna, Gold(GUILD_PRICE - 1));
    let create = |name: &str, color| GuildCommand::Create {
        name: name.to_owned(),
        color,
        emblem: ItemId::RunicRecurve,
    };
    ask(&mut game, anna, create("Corvi", 0));
    assert_eq!(answer(&game, anna), refused(GuildRefusal::NoGold));
    game.set(anna, Gold(GUILD_PRICE + 5));
    ask(&mut game, anna, create("Corvi", 8));
    assert_eq!(answer(&game, anna), refused(GuildRefusal::BadColor));
    assert_eq!(game.resource::<Guilds>().iter().count(), 0);
    ask(&mut game, anna, create("Corvi", 7));
    assert!(answer(&game, anna).is_ok());
    assert_eq!(game.get::<Gold>(anna), Gold(5));
    let spent = game.resource::<Ledger>().total(GoldReason::Guilds);
    assert_eq!(spent, GUILD_PRICE);

    let guild = game.resource::<Guilds>().iter().next().unwrap().clone();
    let names: Vec<&str> = guild.roles.iter().map(|role| role.name.as_str()).collect();
    assert_eq!(names, ["Capo", "Ufficiale", "Recluta"]);
    assert_eq!(guild.tabs.len(), 1);
    assert_eq!(guild.tabs[0].look.name, "Per tutti");
    assert_eq!(guild.tabs[0].access_of(RoleId::OFFICER), Access::ALL);
    assert_eq!(guild.tabs[0].access_of(RoleId::RECRUIT), Access::PUT);
    let tag = game.get::<GuildTag>(anna);
    assert_eq!(
        (tag.id, tag.name.as_str(), tag.color),
        (guild.id, "Corvi", 7)
    );

    // The name is taken, whatever its capital letters.
    let bruno = person(&mut game, BRUNO);
    ask(&mut game, bruno, create("CORVI", 0));
    assert_eq!(answer(&game, bruno), refused(GuildRefusal::NameTaken));
    assert_eq!(game.get::<Gold>(bruno), Gold(GUILD_PRICE));

    let changes = game.resource_mut::<Guilds>().take_changes();
    assert_eq!((changes.guilds.len(), changes.lines.len()), (1, 1));
    let again = game.resource_mut::<Guilds>().take_changes();
    assert_eq!(again, GuildChanges::default());
}

#[test]
fn names_are_letters_digits_and_single_spaces() {
    for good in ["Ali", "Lupi di Brina", "Città 2", &"a".repeat(24)] {
        assert!(is_guild_name(good), "{good}");
    }
    let long = "a".repeat(25);
    let bad = [
        "",
        "ab",
        " Lupi",
        "Lupi ",
        "Lupi  Neri",
        "Lupi\tNeri",
        "Lupi\n",
        "Lu\u{200B}pi",
        "Lupi\u{202E}",
        "Lu\u{AD}pi",
        "\u{3164}\u{3164}\u{3164}",
        "Lupi!",
        "Lupi_Neri",
        "Lu×pi",
        // The same to the eye as "Ape", with another first letter.
        "\u{410}pe",
        &long,
    ];
    for name in bad {
        assert!(!is_guild_name(name), "{name:?}");
    }
}

#[test]
fn a_person_enters_only_when_invited_and_everybody_reads_it() {
    let Pack { mut game, anna, .. } = pack();
    let other = person(&mut game, OUTSIDER);
    ask(&mut game, other, GuildCommand::Answer { accepts: true });
    assert_eq!(answer(&game, other), refused(GuildRefusal::Expired));

    let invite = GuildCommand::Invite {
        name: "ospite 9".to_owned(),
    };
    ask(&mut game, anna, invite.clone());
    assert!(answer(&game, anna).is_ok());
    assert!(heard_by(&game, other).0.iter().any(|news| matches!(
        news,
        GuildNews::Invited { by, guild, .. } if by == "Ospite 1" && guild == "Lupi di Brina"
    )));
    ask(&mut game, anna, invite);
    assert_eq!(answer(&game, anna), refused(GuildRefusal::AlreadyInvited));
    forget(&mut game);
    ask(&mut game, other, GuildCommand::Answer { accepts: true });
    assert!(answer(&game, other).is_ok());
    let told = "Ospite 9 entra nella gilda".to_owned();
    assert!(heard_by(&game, anna).1.contains(&told));
    assert!(game.has::<GuildTag>(other));
}

#[test]
fn invitations_run_out() {
    let Pack { mut game, anna, .. } = pack();
    let other = person(&mut game, OUTSIDER);
    let name = "Ospite 9".to_owned();
    ask(&mut game, anna, GuildCommand::Invite { name });
    game.seconds(31.0);
    ask(&mut game, other, GuildCommand::Answer { accepts: true });
    assert_eq!(answer(&game, other), refused(GuildRefusal::Expired));
    assert!(!game.has::<GuildTag>(other));
}

#[test]
fn the_guild_has_a_top() {
    let Pack {
        mut game,
        guild,
        anna,
        ..
    } = pack();
    for id in 0..(GUILD_MEMBERS - 4) as u64 {
        let member = GuildMember::new(100 + id, "Qualcuno", RoleId::RECRUIT, 0);
        let mut guilds = game.resource_mut::<Guilds>();
        guilds
            .change(guild, |guild| guild.join(member, "Anna"))
            .unwrap();
    }
    let other = person(&mut game, OUTSIDER);
    let name = "Ospite 9".to_owned();
    ask(&mut game, anna, GuildCommand::Invite { name });
    assert_eq!(answer(&game, anna), refused(GuildRefusal::Full));
    assert!(!game.has::<GuildTag>(other));

    for number in 0..GUILD_ROLES - 3 {
        let name = format!("Ruolo {number}");
        ask(&mut game, anna, GuildCommand::AddRole { name, color: 0 });
        assert!(answer(&game, anna).is_ok());
    }
    let name = "Di troppo".to_owned();
    ask(&mut game, anna, GuildCommand::AddRole { name, color: 0 });
    assert_eq!(answer(&game, anna), refused(GuildRefusal::TooManyRoles));
}

/// Every command of a member, as a changed program would send it.
fn forged(guild_tab: TabId) -> Vec<GuildCommand> {
    let everything = Permissions::all();
    vec![
        GuildCommand::Create {
            name: "Altra gilda".to_owned(),
            color: 0,
            emblem: ItemId::RunicRecurve,
        },
        GuildCommand::Invite {
            name: "Ospite 9".to_owned(),
        },
        GuildCommand::Answer { accepts: true },
        GuildCommand::Disband,
        GuildCommand::Expel { member: ANNA },
        GuildCommand::Expel { member: DARIO },
        GuildCommand::Expel { member: CARLA },
        GuildCommand::SetRole {
            member: CARLA,
            role: RoleId::LEADER,
        },
        GuildCommand::SetRole {
            member: DARIO,
            role: RoleId::OFFICER,
        },
        GuildCommand::GiveCommand { member: CARLA },
        GuildCommand::AddRole {
            name: "Mio".to_owned(),
            color: 0,
        },
        GuildCommand::EditRole {
            role: RoleId::RECRUIT,
            name: "Recluta".to_owned(),
            color: 0,
            permissions: everything,
        },
        GuildCommand::EditRole {
            role: RoleId::LEADER,
            name: "Nessuno".to_owned(),
            color: 0,
            permissions: Permissions::NONE,
        },
        GuildCommand::MoveRole {
            role: RoleId::RECRUIT,
            up: true,
        },
        GuildCommand::RemoveRole {
            role: RoleId::OFFICER,
        },
        GuildCommand::SetMessage {
            text: "Ciao".to_owned(),
        },
        GuildCommand::SetLook {
            color: 1,
            emblem: ItemId::RunicRecurve,
        },
        GuildCommand::SetAccess {
            tab: guild_tab,
            role: RoleId::RECRUIT,
            access: Access::ALL,
        },
        GuildCommand::ReadLog { before: None },
    ]
}

#[test]
fn a_recruit_and_a_stranger_change_nothing() {
    let Pack {
        mut game,
        guild,
        carla,
        ..
    } = pack();
    let other = person(&mut game, OUTSIDER);
    let before = game.resource::<Guilds>().get(guild).unwrap().clone();
    let tab = before.tabs[0].id;
    game.resource_mut::<Guilds>().take_changes();
    for command in forged(tab) {
        game.seconds(2.1);
        game.set(carla, Gold(GUILD_PRICE));
        forget(&mut game);
        ask(&mut game, carla, command.clone());
        assert!(answer(&game, carla).is_err(), "{command:?}");
        let read = heard_by(&game, carla).0;
        assert!(
            !read
                .iter()
                .any(|news| matches!(news, GuildNews::Log { .. })),
            "{command:?}"
        );
        // A stranger may create a guild of their own, and nothing else.
        if !matches!(command, GuildCommand::Create { .. }) {
            forget(&mut game);
            ask(&mut game, other, command.clone());
            assert!(answer(&game, other).is_err(), "{command:?}");
        }
    }
    let guilds = game.resource::<Guilds>();
    assert_eq!(guilds.iter().count(), 1);
    let after = guilds.get(guild).unwrap();
    assert_eq!(
        (&after.roles, &after.tabs, &after.message, after.color),
        (&before.roles, &before.tabs, &before.message, before.color)
    );
    let roles: Vec<_> = after.members.iter().map(|it| (it.id, it.role)).collect();
    let expected: Vec<_> = before.members.iter().map(|it| (it.id, it.role)).collect();
    assert_eq!(roles, expected);
    assert!(
        game.resource_mut::<Guilds>()
            .take_changes()
            .lines
            .is_empty()
    );

    // Leaving needs no permission.
    ask(&mut game, carla, GuildCommand::Leave);
    assert!(answer(&game, carla).is_ok());
    assert_eq!(role_of(&game, guild, CARLA), None);
    ask(&mut game, other, GuildCommand::Leave);
    assert_eq!(answer(&game, other), refused(GuildRefusal::NoGuild));
}

#[test]
fn a_new_role_for_the_materials() {
    let Pack {
        mut game,
        guild,
        anna,
        ..
    } = pack();
    let name = "Magazziniere".to_owned();
    ask(&mut game, anna, GuildCommand::AddRole { name, color: 2 });
    let roles = game.resource::<Guilds>().get(guild).unwrap().roles.clone();
    let role = roles[2].id;
    assert_eq!(roles[2].name, "Magazziniere");
    assert_eq!(roles[2].permissions, Permissions::NONE);
    assert_eq!(roles[3].id, RoleId::RECRUIT);
    let tab = game.resource::<Guilds>().get(guild).unwrap().tabs[0].id;
    ask(
        &mut game,
        anna,
        GuildCommand::SetAccess {
            tab,
            role,
            access: Access::new(false, false, true),
        },
    );
    ask(
        &mut game,
        anna,
        GuildCommand::SetRole {
            member: CARLA,
            role,
        },
    );
    let guilds = game.resource::<Guilds>();
    let shared = guilds.get(guild).unwrap();
    // Taking implies seeing.
    assert_eq!(shared.access(CARLA, tab), Access::new(true, false, true));
    assert_eq!(shared.access(DARIO, tab), Access::PUT);
    let (lines, _) = game.resource_mut::<Guilds>().log_page(guild, None);
    let texts: Vec<String> = lines.iter().take(3).map(|line| line.what.text()).collect();
    assert_eq!(
        texts,
        [
            "dà a Ospite 3 il ruolo Magazziniere",
            "cambia che cosa può fare Magazziniere nella scheda Per tutti",
            "crea il ruolo Magazziniere",
        ]
    );
}

#[test]
fn nobody_gives_themselves_more_power() {
    let Pack {
        mut game,
        guild,
        anna,
        bruno,
        ..
    } = pack();
    let mut officer = view(&mut game, guild, ANNA)
        .role(RoleId::OFFICER)
        .unwrap()
        .clone();
    officer.permissions = officer.permissions.with(Permission::ManageRoles);
    let edit = |role: &Role, permissions| GuildCommand::EditRole {
        role: role.id,
        name: role.name.clone(),
        color: role.color,
        permissions,
    };
    ask(&mut game, anna, edit(&officer, officer.permissions));
    let seen = view(&mut game, guild, BRUNO);
    assert!(!seen.may_toggle(RoleId::RECRUIT, Permission::BuyTabs));
    assert!(seen.may_toggle(RoleId::RECRUIT, Permission::Invite));
    assert!(!seen.may_edit(RoleId::OFFICER));
    assert!(!seen.may_give(CARLA, RoleId::OFFICER));
    assert!(!seen.may_expel(BRUNO) && !seen.may_expel(ANNA) && seen.may_expel(CARLA));

    let recruit = seen.role(RoleId::RECRUIT).unwrap().clone();
    let wider = Permissions::NONE.with(Permission::BuyTabs);
    ask(&mut game, bruno, edit(&recruit, wider));
    assert_eq!(answer(&game, bruno), refused(GuildRefusal::NotYours));
    ask(&mut game, bruno, edit(&officer, Permissions::all()));
    assert_eq!(answer(&game, bruno), refused(GuildRefusal::NotBelow));
    let promote = GuildCommand::SetRole {
        member: CARLA,
        role: RoleId::OFFICER,
    };
    ask(&mut game, bruno, promote);
    assert_eq!(answer(&game, bruno), refused(GuildRefusal::NotBelow));
    let after = view(&mut game, guild, BRUNO);
    assert_eq!(after.roles, seen.roles);
    assert_eq!(role_of(&game, guild, CARLA), Some(RoleId::RECRUIT));
}

#[test]
fn who_is_away_is_expelled_and_told_on_entering() {
    let Pack {
        mut game,
        guild,
        bruno,
        ..
    } = pack();
    ask(&mut game, bruno, GuildCommand::Expel { member: DARIO });
    assert!(answer(&game, bruno).is_ok());
    assert_eq!(role_of(&game, guild, DARIO), None);
    let changes = game.resource_mut::<Guilds>().take_changes();
    let away = vec![(DARIO, "Lupi di Brina".to_owned())];
    assert_eq!(changes.expelled, Some(away));

    let dario = person(&mut game, DARIO);
    let told = "Non fai più parte della gilda Lupi di Brina".to_owned();
    assert!(heard_by(&game, dario).1.contains(&told));
    assert!(!game.has::<GuildTag>(dario));
    let changes = game.resource_mut::<Guilds>().take_changes();
    assert_eq!(changes.expelled, Some(Vec::new()));
}

#[test]
fn who_is_expelled_while_playing_loses_the_guild_at_once() {
    let Pack {
        mut game,
        anna,
        carla,
        ..
    } = pack();
    game.seconds(1.0);
    forget(&mut game);
    ask(&mut game, anna, GuildCommand::Expel { member: CARLA });
    game.seconds(1.0);
    let (news, lines) = heard_by(&game, carla);
    assert!(news.contains(&GuildNews::Own(None)));
    let told = "Sei stato espulso dalla gilda Lupi di Brina".to_owned();
    assert!(lines.contains(&told));
    assert!(!game.has::<GuildTag>(carla));
}

#[test]
fn members_receive_the_guild_when_it_changes() {
    let Pack {
        mut game,
        anna,
        carla,
        ..
    } = pack();
    game.seconds(1.0);
    forget(&mut game);
    game.seconds(2.0);
    assert!(heard_by(&game, carla).0.is_empty(), "nothing changed");
    let text = "Stasera al drago".to_owned();
    ask(&mut game, anna, GuildCommand::SetMessage { text });
    game.seconds(1.0);
    let news = heard_by(&game, carla).0;
    let [GuildNews::Own(Some(view))] = news.as_slice() else {
        panic!("one copy of the guild: {news:?}");
    };
    assert_eq!(view.message, "Stasera al drago");
    assert_eq!(view.me, CARLA);
    // Dario is not playing.
    assert!(view.member(ANNA).unwrap().is_online);
    assert!(!view.member(DARIO).unwrap().is_online);
}

#[test]
fn a_leader_who_leaves_is_followed_by_the_oldest_officer() {
    let mut game = start();
    let anna = person(&mut game, ANNA);
    let carla = person(&mut game, CARLA);
    let guild = found(&mut game, anna);
    enrol(&mut game, guild, CARLA, RoleId::RECRUIT, 1);
    enrol(&mut game, guild, BRUNO, RoleId::OFFICER, 20);
    enrol(&mut game, guild, DARIO, RoleId::OFFICER, 10);
    forget(&mut game);
    ask(&mut game, anna, GuildCommand::Leave);
    assert_eq!(role_of(&game, guild, DARIO), Some(RoleId::LEADER));
    assert_eq!(role_of(&game, guild, BRUNO), Some(RoleId::OFFICER));
    let told = "Ospite 4 è il nuovo Capo della gilda".to_owned();
    assert!(heard_by(&game, carla).1.contains(&told));
}

#[test]
fn the_command_is_given_and_the_old_leader_steps_down_one() {
    let Pack {
        mut game,
        guild,
        anna,
        bruno,
        ..
    } = pack();
    ask(
        &mut game,
        bruno,
        GuildCommand::GiveCommand { member: CARLA },
    );
    assert_eq!(answer(&game, bruno), refused(GuildRefusal::NotLeader));
    ask(&mut game, anna, GuildCommand::GiveCommand { member: CARLA });
    assert_eq!(role_of(&game, guild, CARLA), Some(RoleId::LEADER));
    assert_eq!(role_of(&game, guild, ANNA), Some(RoleId::OFFICER));
}

#[test]
fn an_absent_leader_loses_the_command() {
    let Pack { game, guild, .. } = pack();
    let mut shared = game.resource::<Guilds>().get(guild).unwrap().clone();
    let long_ago = now() - GUILD_ABSENCE - 60;
    for member in &mut shared.members {
        member.last_seen = long_ago;
    }
    // Nobody can take over: nothing happens.
    assert_eq!(shared.clone().replace_absent_leader(now(), |_| false), None);
    // The leader is playing.
    assert_eq!(
        shared.clone().replace_absent_leader(now(), |id| id == ANNA),
        None
    );
    // Only a recruit played lately.
    shared.members[2].last_seen = now();
    assert_eq!(
        shared.replace_absent_leader(now(), |_| false),
        Some((ANNA, CARLA))
    );
    assert_eq!(shared.role_of(ANNA), Some(RoleId::OFFICER));
}

#[test]
fn a_guild_is_disbanded_only_with_empty_tabs() {
    let Pack {
        mut game,
        guild,
        anna,
        carla,
        ..
    } = pack();
    let tab = game.resource::<Guilds>().get(guild).unwrap().tabs[0].id;
    let put = |game: &mut Game, item| {
        let mut guilds = game.resource_mut::<Guilds>();
        let shared = guilds.get_mut(guild).unwrap();
        shared.tab_mut(tab).unwrap().items[0] = item;
    };
    put(&mut game, Some(Item::new(ItemId::RunicSabre)));
    ask(&mut game, anna, GuildCommand::Disband);
    assert_eq!(answer(&game, anna), refused(GuildRefusal::TabsNotEmpty));
    put(&mut game, None);
    forget(&mut game);
    ask(&mut game, anna, GuildCommand::Disband);
    assert!(answer(&game, anna).is_ok());
    let told = "La gilda Lupi di Brina è stata sciolta".to_owned();
    assert!(heard_by(&game, carla).1.contains(&told));
    assert!(!game.has::<GuildTag>(carla));
    let changes = game.resource_mut::<Guilds>().take_changes();
    assert_eq!(changes.removed, [guild]);
    assert!(changes.lines.is_empty() && changes.guilds.is_empty());
}

#[test]
fn the_last_member_takes_the_guild_with_them() {
    let mut game = start();
    let anna = person(&mut game, ANNA);
    found(&mut game, anna);
    ask(&mut game, anna, GuildCommand::Leave);
    assert_eq!(game.resource::<Guilds>().iter().count(), 0);
    assert!(!game.has::<GuildTag>(anna));
}

fn put(item: ItemId, count: u32) -> LogEvent {
    LogEvent::Put {
        tab: "Per tutti".to_owned(),
        item,
        count,
    }
}

#[test]
fn what_is_moved_again_joins_one_line_and_old_lines_go() {
    let Pack {
        mut game, guild, ..
    } = pack();
    let mut guilds = game.resource_mut::<Guilds>();
    guilds.take_changes();
    let start = now();
    guilds.log_at(guild, "Anna", put(ItemId::LightWood, 2), start);
    guilds.log_at(
        guild,
        "Anna",
        put(ItemId::LightWood, 3),
        start + GUILD_LOG_JOIN,
    );
    let (lines, _) = guilds.log_page_at(guild, None, start + GUILD_LOG_JOIN);
    assert_eq!(lines[0].what, put(ItemId::LightWood, 5));
    // Saved once, with the sum.
    let saved = guilds.take_changes().lines;
    assert_eq!(saved.len(), 1);
    assert_eq!(saved[0].1, lines[0]);

    // Another person, another item or too late: another line.
    let late = start + 3 * GUILD_LOG_JOIN;
    guilds.log_at(guild, "Anna", put(ItemId::LightWood, 1), late);
    guilds.log_at(guild, "Bruno", put(ItemId::LightWood, 1), late);
    guilds.log_at(guild, "Bruno", put(ItemId::Limestone, 1), late);
    assert_eq!(guilds.take_changes().lines.len(), 3);

    let (old, is_last) = guilds.log_page_at(guild, Some(saved[0].1.number), late);
    assert!(is_last);
    assert_eq!(old.last().unwrap().what, LogEvent::Created);
    let (kept, _) = guilds.log_page_at(guild, None, late + GUILD_LOG_TIME);
    assert_eq!(kept.len(), 3);
    let (kept, is_last) = guilds.log_page_at(guild, None, late + GUILD_LOG_TIME + 1);
    assert!(kept.is_empty() && is_last);
}

#[test]
fn the_log_comes_in_pages_the_newest_first() {
    let Pack {
        mut game,
        guild,
        anna,
        ..
    } = pack();
    for number in 0..60 {
        let what = LogEvent::RoleAdded {
            role: number.to_string(),
        };
        game.resource_mut::<Guilds>().log(guild, "Anna", what);
    }
    forget(&mut game);
    ask(&mut game, anna, GuildCommand::ReadLog { before: None });
    let mut own = OwnGuild::default();
    let shared = view(&mut game, guild, ANNA);
    own.hear(GuildNews::Own(Some(Box::new(shared))));
    for news in heard_by(&game, anna).0 {
        own.hear(news);
    }
    assert_eq!((own.log.len(), own.log_is_whole), (50, false));
    let before = own.log.last().map(|line| line.number);
    forget(&mut game);
    ask(&mut game, anna, GuildCommand::ReadLog { before });
    for news in heard_by(&game, anna).0 {
        own.hear(news);
    }
    // The sixty lines and the creation.
    assert_eq!((own.log.len(), own.log_is_whole), (61, true));
    assert!(
        own.log
            .windows(2)
            .all(|pair| pair[0].number > pair[1].number)
    );
    own.hear(GuildNews::Own(None));
    assert!(own.log.is_empty() && own.view.is_none());
}

#[test]
fn the_guild_channel_reaches_only_the_guild() {
    let Pack {
        mut game,
        anna,
        carla,
        ..
    } = pack();
    let other = person(&mut game, OUTSIDER);
    let say = SocialCommand::Say {
        channel: Channel::Guild,
        text: "ciao".to_owned(),
    };
    game.ask(anna, say.clone());
    game.steps(3);
    let voice = Voice::Guild("Ospite 1".to_owned());
    let heard = &game.resource::<Heard>().lines;
    let said: Vec<_> = heard
        .iter()
        .filter(|line| line.message.voice == voice)
        .collect();
    // Anna, Bruno and Carla are playing.
    assert_eq!(said.len(), 3);
    assert!(heard_by(&game, carla).1.contains(&"ciao".to_owned()));
    assert!(!heard_by(&game, other).1.contains(&"ciao".to_owned()));
    game.ask(other, say);
    game.steps(3);
    let refusal = GuildRefusal::NoGuild.message().to_owned();
    assert!(heard_by(&game, other).1.contains(&refusal));
}

fn relation(game: &mut Game, from: Entity, other: Entity) -> Side {
    let world = game.app.world_mut();
    let mut people = world.query::<Allegiance>();
    let mut stance = |entity: Entity| {
        let found = people.get(world, entity).expect("a character");
        Stance::from(found)
    };
    let from = stance(from);
    side_of(from, stance(other))
}

#[test]
fn members_cannot_hurt_each_other_except_in_the_siege() {
    let Pack {
        mut game,
        anna,
        carla,
        ..
    } = pack();
    let other = person(&mut game, OUTSIDER);
    assert_eq!(relation(&mut game, anna, carla), Side::Allied);
    assert_eq!(relation(&mut game, anna, other), Side::Hostile);

    let side = |id| SiegeSide {
        id,
        rank: SideRank::Leader,
    };
    game.set(anna, side(SideId::Wolves));
    assert_eq!(relation(&mut game, anna, carla), Side::Allied);
    game.set(carla, side(SideId::Ravens));
    assert_eq!(relation(&mut game, anna, carla), Side::Hostile);
}
