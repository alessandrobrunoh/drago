//! Who fights: four parties of five for every twenty, the same on both sides.
//! Of each twenty, five are tanks (two who engage and three who defend), five
//! heal and ten do damage.

use bevy::prelude::*;
use bevy_replicon::prelude::ClientId;
use drago_client::{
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
}

impl Role {
    pub const ALL: [Self; 4] = [Self::Tank, Self::Melee, Self::Ranged, Self::Healer];

    pub fn name(self) -> &'static str {
        match self {
            Self::Tank => "Tank",
            Self::Melee => "Mischia",
            Self::Ranged => "Distanza",
            Self::Healer => "Cure",
        }
    }
}

/// What one of the five wears.
#[derive(Clone, Copy)]
pub struct Build {
    pub role: Role,
    /// A tank that opens the fights; the others hold the front and defend.
    pub is_engager: bool,
    weapon: ItemId,
    rune: Rune,
    spells: [SpellId; 3],
    helmet: (ItemId, SpellId),
    armor: (ItemId, SpellId),
    boots: (ItemId, SpellId),
    food: ItemId,
    potion: ItemId,
}

/// A tank that goes in first, with the pull or the grip.
fn engager(kind: usize) -> Build {
    use ItemId as I;
    use SpellId as S;
    let is_even = kind.is_multiple_of(2);
    Build {
        role: Role::Tank,
        is_engager: true,
        weapon: if is_even {
            I::RunicFlamberge3
        } else {
            I::RunicCrook3
        },
        rune: Rune::Stone,
        spells: if is_even {
            [S::RunicSlice, S::RunicFlank, S::RunicTidalPull]
        } else {
            [S::RunicSpark, S::RunicLeap, S::RunicGrip]
        },
        helmet: (
            I::PlateHelmet3,
            if is_even { S::BattleRoar } else { S::Taunt },
        ),
        armor: (I::PlateArmor3, S::StoneSkin),
        boots: (
            I::PlateBoots3,
            if is_even { S::Charge } else { S::HeavyStep },
        ),
        food: I::MushroomSoup,
        potion: I::StonePotion,
    }
}

/// A tank that holds the front beside them and protects who is clapped.
fn defender(kind: usize) -> Build {
    use ItemId as I;
    use SpellId as S;
    let is_even = kind.is_multiple_of(2);
    Build {
        role: Role::Tank,
        is_engager: false,
        weapon: if is_even {
            I::RunicCrook3
        } else {
            I::RunicFlamberge3
        },
        rune: Rune::Stone,
        spells: if is_even {
            [S::RunicSpark, S::RunicBarrier, S::RunicGrip]
        } else {
            [S::RunicSlice, S::RunicWave, S::RunicTidalPull]
        },
        helmet: (I::PlateHelmet3, S::BattleRoar),
        armor: (I::PlateArmor3, S::Bulwark),
        boots: (I::PlateBoots3, S::HeavyStep),
        food: I::MushroomSoup,
        potion: I::StonePotion,
    }
}

fn leather(role: Role, weapon: ItemId, spells: [SpellId; 3], boots: SpellId) -> Build {
    use ItemId as I;
    use SpellId as S;
    Build {
        role,
        is_engager: false,
        weapon,
        rune: Rune::Fire,
        spells,
        helmet: (I::LeatherHelmet3, S::Purify),
        armor: (I::LeatherJacket3, S::PatchUp),
        boots: (I::LeatherBoots3, boots),
        food: I::HunterStew,
        potion: I::HealingPotion,
    }
}

/// Four ways of doing damage up close.
fn blade(kind: usize) -> Build {
    use ItemId as I;
    use SpellId as S;
    let (weapon, spells, boots) = match kind % 4 {
        0 => (
            I::RunicSabre3,
            [S::RunicSlice, S::RunicWave, S::RunicDance],
            S::Dodge,
        ),
        1 => (
            I::RunicFlamberge3,
            [S::RunicThrust, S::RunicOverhead, S::RunicTidalPull],
            S::Dodge,
        ),
        2 => (
            I::RunicSabre3,
            [S::RunicThrust, S::RunicFlank, S::RunicDance],
            S::Sprint,
        ),
        _ => (
            I::RunicFlamberge3,
            [S::RunicSlice, S::RunicWave, S::RunicTidalPull],
            S::Sprint,
        ),
    };
    leather(Role::Melee, weapon, spells, boots)
}

/// Three ways of doing damage from afar.
fn shooter(kind: usize) -> Build {
    use ItemId as I;
    use SpellId as S;
    let (weapon, spells) = match kind % 3 {
        0 => (
            I::RunicLongbow3,
            [S::RunicArrow, S::RunicBackflip, S::RunicSkyRain],
        ),
        1 => (
            I::RunicRod3,
            [S::RunicOrb, S::RunicCircle, S::RunicCataclysm],
        ),
        _ => (
            I::RunicRecurve3,
            [S::RunicArrow, S::RunicFan, S::RunicDragonArrow],
        ),
    };
    leather(Role::Ranged, weapon, spells, S::Dodge)
}

fn healer(kind: usize) -> Build {
    use ItemId as I;
    use SpellId as S;
    let (weapon, spells, helmet, armor, boots) = match kind % 5 {
        0 => (
            I::RunicRod3,
            [S::RunicSpark, S::RunicCircle, S::RunicCataclysm],
            S::Purity,
            S::ProtectionCircle,
            S::Tailwind,
        ),
        1 => (
            I::RunicCrook3,
            [S::RunicSpark, S::RunicCircle, S::RunicGrip],
            S::LifeThread,
            S::Barrier,
            S::LightStep,
        ),
        2 => (
            I::RunicRod3,
            [S::RunicOrb, S::RunicCircle, S::RunicCataclysm],
            S::Inspiration,
            S::ProtectionCircle,
            S::Gust,
        ),
        3 => (
            I::RunicCrook3,
            [S::RunicSpark, S::RunicBarrier, S::RunicGrip],
            S::Purity,
            S::Barrier,
            S::Tailwind,
        ),
        _ => (
            I::RunicRod3,
            [S::RunicSpark, S::RunicBarrier, S::RunicCataclysm],
            S::LifeThread,
            S::ProtectionCircle,
            S::LightStep,
        ),
    };
    Build {
        role: Role::Healer,
        is_engager: false,
        weapon,
        rune: Rune::Holy,
        spells,
        helmet: (I::ClothHood3, helmet),
        armor: (I::ClothRobe3, armor),
        boots: (I::ClothSandals3, boots),
        food: I::FrostBread,
        potion: I::HealingPotion,
    }
}

/// The five of a party. Four parties make a twenty, then they repeat.
pub fn party(kind: usize) -> [Build; PARTY] {
    match kind % 4 {
        0 => [engager(0), defender(0), blade(0), shooter(0), healer(0)],
        1 => [defender(1), blade(1), shooter(1), healer(1), healer(4)],
        2 => [engager(1), blade(2), shooter(2), shooter(0), healer(2)],
        _ => [defender(2), blade(3), blade(0), shooter(1), healer(3)],
    }
}

impl Build {
    /// Line in the formation, from the front: tanks, those who strike up close,
    /// those who shoot, the healers.
    pub fn rank(&self) -> usize {
        match self.role {
            Role::Tank => 0,
            Role::Melee => 1,
            Role::Ranged => 2,
            Role::Healer => 3,
        }
    }

    /// Changes what is worn for the defences of the engages: the tanks who hold
    /// get the aura, the ground and the phalanx, who heals with the Pastorale
    /// the sanctuary.
    fn take_defences(&mut self) {
        use ItemId as I;
        use SpellId as S;
        match self.role {
            Role::Tank if !self.is_engager => {
                self.helmet = (I::PlateHelmet3, S::DauntingAura);
                self.armor = (I::PlateArmor3, S::HallowedGround);
                self.boots = (I::PlateBoots3, S::Phalanx);
            }
            Role::Healer if self.weapon == I::RunicCrook3 => {
                self.spells[1] = S::RunicSanctuary;
            }
            _ => {}
        }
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
        for (slot, (id, spell)) in [
            (Slot::Helmet, self.helmet),
            (Slot::Armor, self.armor),
            (Slot::Shoes, self.boots),
        ] {
            wear(Item::new(id), slot, &[spell]);
        }
        wear(Item::stack(self.food, 3), Slot::Food, &[]);
        wear(Item::stack(self.potion, 5), Slot::Potion, &[]);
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
            item: self.food,
        }
    }
}

/// The party as it goes to battle, with the defences of the engages or with what
/// was worn before them.
pub fn armed(kind: usize, has_defences: bool) -> [Build; PARTY] {
    let mut five = party(kind);
    if has_defences {
        for build in &mut five {
            build.take_defences();
        }
        // Two fragile ones who can leave the fight: the third of these two.
        if matches!(kind % 4, 1 | 2) {
            five[2].helmet = (ItemId::IceHelmet3, SpellId::IceBlock);
        }
    }
    five
}

/// Spawns a character of a party, on a side.
pub fn spawn(world: &mut World, person: NewPlayer, side: Team, party: u32) -> Entity {
    world.spawn((person.into_bundle(), side, Party(party))).id()
}
