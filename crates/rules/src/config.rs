//! General values shared by the whole game. Distances are in tiles, times in seconds.

/// Seed of the generated map: the same seed always gives the same map.
pub const MAP_SEED: u64 = 0x00D2_A607;
/// Side of the square map.
pub const MAP_SIZE: usize = 704;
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
/// Chance that a small enemy drops a piece of plate equipment.
pub const DROP_CHANCE: f32 = 0.15;

/// Immunity to further stuns once a stun ends.
pub const STUN_IMMUNITY: f32 = 3.0;

/// Slots in the bag, equipped items excluded.
pub const BAG_SLOTS: usize = 24;
/// Slots in the dragon's chest.
pub const CHEST_SLOTS: usize = 6;
/// Distance at which the player can use the chest or pick up an item.
pub const REACH: f32 = 1.8;
