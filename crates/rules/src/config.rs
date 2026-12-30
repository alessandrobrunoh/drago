//! General values shared by the whole game. Distances are in tiles, times in seconds.

/// Seed of the generated map: the same seed always gives the same map.
pub const MAP_SEED: u64 = 0x00D2_A607;
/// Side of the open world, the square where everybody lives.
pub const WORLD_SIZE: usize = 704;
/// Side of the whole map: beyond the open world there is the void, with the
/// floors of the dungeons, and the island of the battles in the last corner.
pub const MAP_SIZE: usize = 1088;
/// Side of a map chunk, the unit in which scenery and enemies are activated.
pub const CHUNK_SIZE: usize = 16;
/// Chunks kept active on each side of a player's chunk.
pub const ACTIVE_CHUNK_RADIUS: i32 = 1;

/// Simulation steps per second, independent of the drawn frames.
pub const TICKS_PER_SECOND: f64 = 60.0;
/// Simulation steps between two updates sent by the server: 20 per second.
pub const STEPS_PER_UPDATE: u32 = 3;

/// Port of the server, both for the login and for the game.
pub const SERVER_PORT: u16 = 4700;

/// Farthest tile a path search can reach from its start.
pub const PATH_RADIUS: i32 = 32;

/// A spell asked at most this many seconds before it is ready starts on its own.
pub const CAST_BUFFER: f32 = 0.45;

/// Seconds between the player's death and the return to the starting point.
pub const PLAYER_RESPAWN: f32 = 3.0;

/// Length of the dragon's death animation; the chest opens when it ends.
pub const DRAGON_DEATH: f32 = 1.5;
/// Seconds after the dragon's death when its return is announced on the ground.
pub const DRAGON_WARNING: f32 = 55.0;
/// Seconds after the dragon's death when it comes back.
pub const DRAGON_RESPAWN: f32 = 60.0;
/// Pause between two dragon spells.
pub const DRAGON_PAUSE: f32 = 1.5;

/// Seconds before a defeated camp can fill up again.
pub const CAMP_RESPAWN: f32 = 90.0;
/// Chance that the dragon's chest also holds a cub of Vharok.
pub const CUB_CHANCE: f32 = 0.1;

/// Seconds without a kind of control after which it works in full again.
pub const CONTROL_MEMORY: f32 = 15.0;

/// Seconds for which who hit a player counts for Focus Fire.
pub const FOCUS_TIME: f32 = 5.0;
/// The person that starts to lower the damage, how much each one does, and the
/// most that all of them can do.
pub const FOCUS_FROM: usize = 3;
pub const FOCUS_STEP: f32 = 0.05;
pub const FOCUS_MOST: f32 = 0.3;

/// The same for a blow that takes many people, which hurts more.
pub const ESCALATION_FROM: usize = 3;
pub const ESCALATION_STEP: f32 = 0.05;
pub const ESCALATION_MOST: f32 = 0.25;

/// Seconds without blows that end a fight.
pub const COMBAT_TIME: f32 = 10.0;
/// Seconds after a blow in which a living opponent still holds a player, even
/// without having them in mind.
pub const OPPONENT_MEMORY: f32 = 2.0;
/// How many times faster the mana comes back in peace.
pub const PEACE_MANA: f32 = 3.5;

/// Seconds that a character defeated by an enemy stays on the ground.
pub const KO_TIME: f32 = 30.0;
/// The same for who was also fighting against another player.
pub const KO_PVP_TIME: f32 = 180.0;
/// Seconds after a blow between players in which one still fights them.
pub const PVP_MEMORY: f32 = 10.0;
/// Seconds to finish who is on the ground.
pub const FINISH_TIME: f32 = 5.0;
/// Share of the health of who gets up alone.
pub const REVIVE_HEALTH: f32 = 0.3;
/// Seconds after getting up in which the enemies do not attack.
pub const REVIVE_GRACE: f32 = 3.0;
/// Seconds of a fight that the recap of the damage tells, at most.
pub const RECAP_MEMORY: f64 = 60.0;
/// Seconds without blows after which the recap starts again.
pub const RECAP_PAUSE: f64 = 10.0;
/// Opponents told one by one in the recap: the others are summed.
pub const RECAP_ROWS: usize = 6;

/// Distance from an animal left on the ground at which it goes away.
pub const MOUNT_RANGE: f32 = 8.0;
/// Seconds to climb back on an animal that is still there.
pub const REMOUNT_TIME: f32 = 1.0;
/// Share of its health that an animal gets back each second in peace.
pub const MOUNT_REGEN: f32 = 0.03;

/// Letters in a message.
pub const LONGEST_MESSAGE: usize = 120;
/// Messages that a person can send in [`MESSAGES_TIME`] seconds.
pub const MESSAGES: usize = 5;
pub const MESSAGES_TIME: f32 = 10.0;
/// People in a party.
pub const PARTY_SIZE: usize = 5;
/// Distance from a fallen enemy at which one has a part of its Fame.
pub const FAME_RANGE: f32 = 30.0;
/// Seconds to answer an invitation.
pub const INVITATION_TIME: f32 = 30.0;
/// Enemies that a person creates with a single `/spawn`.
pub const SUMMONED_AT_ONCE: usize = 10;
/// Those of the same person alive together.
pub const MOST_SUMMONED: usize = 30;
/// Seconds before they go away.
pub const SUMMONED_TIME: f32 = 300.0;

/// People in each team of a battle, at most.
pub const TEAM_SIZE: usize = 10;
/// Seconds between the last person who gets ready and the battle.
pub const COUNTDOWN_TIME: f32 = 10.0;
/// Longest battle, in seconds.
pub const BATTLE_TIME: f32 = 10.0 * 60.0;
/// Seconds to look at the result before going home.
pub const RESULT_TIME: f32 = 10.0;
/// Points of each team at the start. Without points the battle is lost.
pub const BATTLE_POINTS: u16 = 500;
/// Points that a team loses when one of its people dies.
pub const DEATH_POINTS: u16 = 10;
/// Seconds between death and return, during a battle.
pub const BATTLE_RESPAWN: f32 = 8.0;
/// Seconds in which each tower takes away one point from the other team.
pub const TOWER_DAMAGE_TIME: f32 = 2.0;
/// Seconds that one person alone needs to capture a neutral tower.
pub const CAPTURE_TIME: f32 = 10.0;
/// Distance from a tower at which one takes part in the capture.
pub const TOWER_RADIUS: f32 = 5.0;
/// Radius of the protected area around the start of each team.
pub const BASE_RADIUS: f32 = 7.0;

/// Slots in the bag, equipped items excluded.
pub const BAG_SLOTS: usize = 64;
/// Pieces of a material in one slot, at most.
pub const STACK: u8 = 99;
/// Potions or portions of food in their place of the equipment, at most.
pub const WORN_STACK: u8 = 10;
/// Slots in the vault of the city, the same for everybody. The database knows
/// this number too.
pub const VAULT_SLOTS: usize = 48;
/// Kilograms that a tab of the vault holds, Principale too.
pub const TAB_WEIGHT: f32 = 1000.0;
/// Letters in the name of a tab, at most. The database knows this number too.
pub const TAB_NAME: usize = 16;
/// Colors to choose from for a tab, a guild and a role.
pub const TAB_COLOR_COUNT: u8 = 8;
/// Gold for a tab of one's own, for each tab that one has.
pub const OWN_TAB_PRICE: u64 = 2000;
/// Gold for a tab of a guild, for each tab that the guild has.
pub const GUILD_TAB_PRICE: u64 = 4000;
/// Changes to the tabs that one person can ask in a second.
pub const VAULT_REQUESTS: usize = 5;
/// Gold to create a guild.
pub const GUILD_PRICE: u64 = 2000;
/// Letters in the name of a guild, at least and at most. The database knows these
/// numbers too.
pub const GUILD_NAME: std::ops::RangeInclusive<usize> = 3..=24;
/// Letters in the name of a role, at most.
pub const ROLE_NAME: usize = 16;
/// Letters in the message of a guild, at most.
pub const GUILD_MESSAGE: usize = 120;
/// People in a guild, at most.
pub const GUILD_MEMBERS: usize = 50;
/// Roles of a guild, at most.
pub const GUILD_ROLES: usize = 10;
/// Seconds that a line stays in the log of a guild.
pub const GUILD_LOG_TIME: u64 = 30 * 24 * 60 * 60;
/// Lines of the log of one guild, at most.
pub const GUILD_LOG_LINES: usize = 5000;
/// Seconds within which what is moved again joins the same line.
pub const GUILD_LOG_JOIN: u64 = 60;
/// Lines of the log sent for each request.
pub const GUILD_LOG_PAGE: usize = 50;
/// Seconds after which a leader who does not play loses the command.
pub const GUILD_ABSENCE: u64 = 30 * 24 * 60 * 60;
/// Requests about a guild that a person can make in [`GUILD_REQUESTS_TIME`]
/// seconds.
pub const GUILD_REQUESTS: usize = 30;
pub const GUILD_REQUESTS_TIME: f32 = 10.0;
/// Kilograms that a person on foot carries without slowing down.
pub const CARRY_ON_FOOT: f32 = 100.0;
/// Share of the speed lost for each kilogram over the limit.
pub const BURDEN_PER_KILO: f32 = 0.0035;
/// Share of the speed that the weight takes away, at most.
pub const MOST_BURDEN: f32 = 0.7;
/// Slots in the dragon's chest.
pub const CHEST_SLOTS: usize = 6;
/// Dragon scales in the chest after each victory: enough for one spear.
pub const SCALES: u8 = 5;
/// Gold of a new character. The database knows this number too.
pub const START_GOLD: u64 = 1000;
/// Gold for a rune, the same for all of them.
pub const RUNE_PRICE: u64 = 300;
/// Gold to change the rune of a weapon of each tier.
pub const RUNE_CHANGE_PRICES: [u64; 3] = [150, 300, 600];
/// Gold to repair a piece of each tier from 1% to 100%, before the fee.
pub const REPAIR_PRICES: [u64; 3] = [100, 200, 400];
/// Seconds before a sack or a pile of Gold on the ground disappears with what is
/// in it.
pub const SACK_TIME: f32 = 180.0;
/// Seconds after it falls before a pile of Gold can be picked up: who fights at
/// arm's length must see it.
pub const PILE_DELAY: f32 = 0.5;
/// Tiles from a pile of Gold, in each direction, at which it is picked up.
pub const PILE_REACH: i32 = 1;
/// Distance at which the player can use a chest or a sack, talk or gather.
pub const REACH: f32 = 1.8;
/// Walking farther than this from a chest or from a crafter closes the window.
pub const WALK_AWAY: f32 = 4.0;

/// Highest price of one piece in a market.
pub const HIGHEST_PRICE: u32 = 1_000_000;
/// Pieces of a material in one order, at most.
pub const ORDER_PIECES: u16 = 999;
/// Orders and things to collect that a person can have in each market.
pub const ORDER_PLACES: usize = 20;
/// Real days after which an order ends.
pub const ORDER_DAYS: u64 = 30;
/// Percentage of a sale asked by a merchant in the middle of the city. It goes
/// down to zero at its border.
pub const MERCHANT_FEE: f32 = 2.0;
/// Requests to a market that a person can make each second.
pub const MARKET_REQUESTS: usize = 10;

/// Radius of the city around the starting point. Inside nobody can be hurt.
pub const CITY_RADIUS: f32 = 20.0;

/// Pieces in a tree or in a rock.
pub const PIECES: u8 = 5;
/// Seconds after the last piece taken when a tree or a rock is full again: near
/// the start and in the rest of the world.
pub const REGROWTH_NEAR: f32 = 45.0;
pub const REGROWTH: f32 = 120.0;
/// Distance from the start within which trees and rocks fill up sooner.
pub const NEAR_CITY: f32 = 40.0;
/// Seconds to gather one piece, by tier of the material, before the help of the
/// tool. Only the first tier is gathered with bare hands.
pub const GATHER_TIMES: [f32; 3] = [2.0, 4.0, 6.0];
/// Share of that time that the right tool leaves, by tier of the tool.
pub const TOOL_FACTORS: [f32; 3] = [0.6, 0.4, 0.25];

/// Seconds to stand still at a portal before going through.
pub const PORTAL_TIME: f32 = 3.0;
/// The same at the ways between the floors of a dungeon.
pub const STAIRS_TIME: f32 = 1.0;
/// Seconds of the loading screen after a portal. Who plays gives no orders.
pub const LOADING_TIME: f32 = 1.5;
/// Seconds after the loading during which nobody can hurt who arrived.
pub const SHELTER_TIME: f32 = 3.0;
/// Tiles between two portals in the open world, at least.
pub const PORTAL_SPACING: f32 = 60.0;
/// A portal does not appear closer than this to a player.
pub const PORTAL_DISTANCE: f32 = 20.0;
/// Seconds between the end of a dungeon and its next portal, somewhere else.
pub const PORTAL_REST: f32 = 60.0;
/// Seconds after the death of the boss when the portal goes away, and when who
/// is still inside is taken out.
pub const PORTAL_FADE: f32 = 60.0;
pub const DUNGEON_END: f32 = 5.0 * 60.0;
/// Seconds without anybody inside after which a dungeon already entered closes.
pub const DUNGEON_ABANDONED: f32 = 30.0 * 60.0;
/// Pieces of a material of the last tier in the chest of a dungeon.
pub const DUNGEON_PIECES: u8 = 10;
/// Chance that the chest of a dungeon also holds a frost wolf.
pub const DUNGEON_WOLF: f32 = 0.1;
/// Enemies left on a floor when the map starts to show them.
pub const STRAGGLERS: u16 = 3;
/// A small chest is closed while somebody who lives this close to it is alive.
pub const CHEST_GUARD: f32 = 10.0;
/// Pieces of a material of the second tier in a small chest.
pub const SMALL_PIECES: u8 = 4;
/// Chance that a small chest also holds a piece of equipment.
pub const SMALL_LUCK: f32 = 0.25;

/// Seconds to stand still at a brazier to light it, and to put it out.
pub const LIGHT_TIME: f32 = 1.5;
pub const SNUFF_TIME: f32 = 0.5;
