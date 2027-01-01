//! Who fights: four parties of five for every twenty, the same on both sides.
//! Of each twenty, five are tanks (two who engage and three who defend), four
//! heal, three support and eight do damage, half of them up close.

use bevy::prelude::*;
use bevy_replicon::prelude::ClientId;
use drago_rules::{
    actors::{
        Player,
        player::{NewPlayer, PlayerCommand},
    },
    battle::Team,
    combat::spells::SpellId,
    fame::Fame,
    gold::Gold,
    items::{
        catalog::{ItemId, Rune, Slot},
        inventory::{Inventory, Item, Place},
    },
    net::Controller,
    social::Party,
};

pub const PARTY: usize = 5;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Tank,
    Melee,
    Ranged,
    Healer,
    Support,
}

/// Length of the lists that hold something for each role, in the order of
/// [`Role::ALL`].
pub const ROLES: usize = Role::ALL.len();

impl Role {
    pub const ALL: [Self; 5] = [
        Self::Tank,
        Self::Melee,
        Self::Ranged,
        Self::Healer,
        Self::Support,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tank => "Tank",
            Self::Melee => "Mischia",
            Self::Ranged => "Distanza",
            Self::Healer => "Cure",
            Self::Support => "Supporto",
        }
    }

    /// Those who strike, whom the others make stronger.
    pub fn deals_damage(self) -> bool {
        matches!(self, Self::Melee | Self::Ranged)
    }

    /// Those who stand behind the others and fall first when reached.
    pub fn is_fragile(self) -> bool {
        matches!(self, Self::Ranged | Self::Healer | Self::Support)
    }

    /// The rune that makes a weapon fit for the role.
    pub fn rune(self) -> Rune {
        match self {
            Self::Tank => Rune::Stone,
            Self::Melee | Self::Ranged => Rune::Fire,
            Self::Healer => Rune::Holy,
            Self::Support => Rune::Arcane,
        }
    }

    fn meal(self) -> (ItemId, ItemId) {
        match self {
            Self::Tank => (ItemId::MushroomSoup, ItemId::StonePotion),
            Self::Melee | Self::Ranged => (ItemId::HunterStew, ItemId::HealingPotion),
            Self::Healer | Self::Support => (ItemId::FrostBread, ItemId::HealingPotion),
        }
    }
}

/// What one of the five wears. Helmet, armour and shoes are the same for all.
#[derive(Clone, Copy, Debug)]
pub struct Build {
    pub role: Role,
    /// A tank that opens the fights; the others hold the front and defend.
    pub is_engager: bool,
    pub weapon: ItemId,
    pub rune: Rune,
    pub spells: [SpellId; 3],
    pub helmet: SpellId,
    pub boots: SpellId,
}

fn build(
    role: Role,
    weapon: ItemId,
    spells: [SpellId; 3],
    helmet: SpellId,
    boots: SpellId,
) -> Build {
    Build {
        role,
        is_engager: false,
        weapon,
        rune: role.rune(),
        spells,
        helmet,
        boots,
    }
}

/// A tank that goes in first, with the silence of the sword or the meteorite.
fn engager(kind: usize) -> Build {
    use SpellId as S;
    let (weapon, spells) = if kind.is_multiple_of(2) {
        (
            ItemId::RunicSabre3,
            [S::RunicStrike, S::RunicOverhead, S::RunicHush],
        )
    } else {
        (
            ItemId::RunicRod3,
            [S::RunicCircle, S::RunicFireArt, S::RunicMeteor],
        )
    };
    Build {
        is_engager: true,
        ..build(Role::Tank, weapon, spells, S::VitalShield, S::Rush)
    }
}

/// A tank that holds the front beside them and protects who is clapped.
fn defender(kind: usize) -> Build {
    use SpellId as S;
    let (weapon, spells, helmet) = if kind.is_multiple_of(2) {
        (
            ItemId::RunicRod3,
            [S::RunicOrb, S::RunicBarrier, S::RunicMeteor],
            S::VitalShield,
        )
    } else {
        (
            ItemId::RunicSabre3,
            [S::RunicSpin, S::RunicOverhead, S::RunicHush],
            S::Purification,
        )
    };
    build(Role::Tank, weapon, spells, helmet, S::Roll)
}

/// Four ways of doing damage up close.
fn blade(kind: usize) -> Build {
    use SpellId as S;
    let (primary, secondary, boots) = match kind % 4 {
        0 => (S::RunicStrike, S::RunicDance, S::Roll),
        1 => (S::RunicSpin, S::RunicOverhead, S::Roll),
        2 => (S::RunicStrike, S::RunicOverhead, S::Rush),
        _ => (S::RunicSpin, S::RunicDance, S::Rush),
    };
    build(
        Role::Melee,
        ItemId::RunicSabre3,
        [primary, secondary, S::RunicHush],
        S::VitalShield,
        boots,
    )
}

/// Three ways of doing damage from afar.
fn shooter(kind: usize) -> Build {
    use SpellId as S;
    let (weapon, spells) = match kind % 3 {
        0 => (
            ItemId::RunicLongbow3,
            [S::RunicArrow, S::RunicExplosiveArrows, S::RunicDemonArrow],
        ),
        1 => (
            ItemId::RunicRod3,
            [S::RunicCircle, S::RunicFireArt, S::RunicMeteor],
        ),
        _ => (
            ItemId::RunicLongbow3,
            [S::RunicFan, S::RunicSkyArrow, S::RunicDemonArrow],
        ),
    };
    build(Role::Ranged, weapon, spells, S::Concentration, S::Roll)
}

fn healer(kind: usize) -> Build {
    use SpellId as S;
    let (weapon, spells, helmet) = match kind % 4 {
        0 => (
            ItemId::RunicRod3,
            [S::RunicOrb, S::RunicBarrier, S::RunicMeteor],
            S::Purification,
        ),
        1 => (
            ItemId::RunicRod3,
            [S::RunicCircle, S::RunicFireArt, S::RunicMeteor],
            S::Concentration,
        ),
        2 => (
            ItemId::RunicLongbow3,
            [S::RunicFan, S::RunicSkyArrow, S::RunicDemonArrow],
            S::Purification,
        ),
        _ => (
            ItemId::RunicRod3,
            [S::RunicOrb, S::RunicFireArt, S::RunicMeteor],
            S::Concentration,
        ),
    };
    build(Role::Healer, weapon, spells, helmet, S::Roll)
}

/// Three ways of changing a fight without healing: who shields the group, who
/// takes the buffs of the enemies from afar, who does it among them.
fn support(kind: usize) -> Build {
    use SpellId as S;
    let (weapon, spells, boots) = match kind % 3 {
        0 => (
            ItemId::RunicRod3,
            [S::RunicCircle, S::RunicFireArt, S::RunicMeteor],
            S::Roll,
        ),
        1 => (
            ItemId::RunicLongbow3,
            [S::RunicArrow, S::RunicSkyArrow, S::RunicDemonArrow],
            S::Roll,
        ),
        _ => (
            ItemId::RunicSabre3,
            [S::RunicStrike, S::RunicDance, S::RunicHush],
            S::Rush,
        ),
    };
    build(Role::Support, weapon, spells, S::Purification, boots)
}

/// The five of a party. Four parties make a twenty, then they repeat.
fn party(kind: usize) -> [Build; PARTY] {
    match kind % 4 {
        0 => [engager(0), defender(0), blade(0), shooter(0), healer(0)],
        1 => [defender(1), blade(1), shooter(1), healer(1), support(0)],
        2 => [engager(1), blade(2), shooter(2), healer(2), support(1)],
        _ => [defender(2), blade(3), shooter(3), healer(3), support(2)],
    }
}

/// The party that fights alone: one for each role.
fn alone() -> [Build; PARTY] {
    [engager(0), blade(0), shooter(1), healer(0), support(0)]
}

/// The parties of a side.
pub fn parties(size: usize) -> Vec<[Build; PARTY]> {
    if size <= PARTY {
        return vec![alone()];
    }
    (0..size / PARTY).map(party).collect()
}

/// What somebody of a role wears with the weapon they chose: as one of the
/// armies, or with the usual spells of the weapon when nobody carries it.
pub fn chosen(role: Role, weapon: ItemId) -> Build {
    use SpellId as S;
    type Kind = (fn(usize) -> Build, usize);
    let kinds: &[Kind] = match role {
        Role::Tank => &[(engager, 2), (defender, 2)],
        Role::Melee => &[(blade, 4)],
        Role::Ranged => &[(shooter, 3)],
        Role::Healer => &[(healer, 4)],
        Role::Support => &[(support, 3)],
    };
    let known = kinds
        .iter()
        .flat_map(|&(build, count)| (0..count).map(build))
        .find(|build| build.weapon == weapon);
    if let Some(build) = known {
        return build;
    }
    let (first, _) = kinds[0];
    let spells = match weapon {
        ItemId::RunicSabre3 => [S::RunicStrike, S::RunicOverhead, S::RunicHush],
        ItemId::RunicLongbow3 => [S::RunicFan, S::RunicSkyArrow, S::RunicDemonArrow],
        ItemId::RunicRod3 => [S::RunicOrb, S::RunicFireArt, S::RunicMeteor],
        // Not a weapon of these battles: the first of the role.
        _ => return first(0),
    };
    Build {
        weapon,
        spells,
        ..first(0)
    }
}

impl Build {
    /// Line in the formation, from the front: tanks, those who strike up close,
    /// those who shoot, the supports, the healers.
    pub fn rank(&self) -> usize {
        match self.role {
            Role::Tank => 0,
            Role::Melee => 1,
            Role::Ranged => 2,
            Role::Support => 3,
            Role::Healer => 4,
        }
    }

    /// The spells of the keys, in the order of `SpellKey::ALL`.
    pub fn keys(&self) -> [SpellId; 6] {
        let [first, second, third] = self.spells;
        [
            first,
            second,
            third,
            self.helmet,
            SpellId::Bubble,
            self.boots,
        ]
    }

    fn inventory(&self) -> Inventory {
        let mut inventory = Inventory::empty();
        let mut wear = |mut item: Item, slot: Slot, spells: &[SpellId]| {
            for spell in spells {
                assert!(item.choose(*spell), "the item gives the spell");
            }
            assert!(inventory.add(item), "the bag has room");
            let place = (0..)
                .map(Place::Bag)
                .find(|place| inventory.carried(*place).is_some_and(|it| it.id == item.id))
                .expect("it was just added");
            assert!(
                inventory.swap(place, Place::Equipped(slot), None),
                "it can be worn"
            );
        };
        let mut weapon = Item::new(self.weapon);
        weapon.rune = Some(self.rune);
        wear(weapon, Slot::Weapon, &self.spells);
        for (slot, id, spell) in [
            (Slot::Helmet, ItemId::PlateHelmet3, self.helmet),
            (Slot::Armor, ItemId::PlateArmor3, SpellId::Bubble),
            (Slot::Shoes, ItemId::PlateBoots3, self.boots),
        ] {
            wear(Item::new(id), slot, &[spell]);
        }
        let (food, potion) = self.role.meal();
        wear(Item::stack(food, 3), Slot::Food, &[]);
        wear(Item::stack(potion, 5), Slot::Potion, &[]);
        inventory
    }

    /// The character, with the side and the party. A fighter without a name has
    /// nothing written over its head.
    pub fn person(&self, id: u64, client: ClientId, position: Vec2) -> NewPlayer {
        NewPlayer {
            player: Player {
                id,
                name: String::new(),
            },
            controller: Controller(Some(client)),
            position,
            health: None,
            inventory: self.inventory(),
            tabs: default(),
            gold: Gold::default(),
            fame: Fame::default(),
            lasting: Vec::new(),
        }
    }

    /// Before the battle, when eating is still allowed.
    pub fn meal(&self) -> PlayerCommand {
        PlayerCommand::Consume {
            place: Place::Equipped(Slot::Food),
            item: self.role.meal().0,
        }
    }
}

/// Spawns a character of a party, on a side.
pub fn spawn(world: &mut World, person: NewPlayer, side: Team, party: u32) -> Entity {
    world.spawn((person.into_bundle(), side, Party(party))).id()
}
