use drago_macros::buff;

/// Near the field banners of one's guild, one level for each, up to three. Who
/// stands there gives and takes the levels away: the time only has to be long
/// enough never to run out first, and nothing can purge it.
#[buff(
    key = "bannered",
    name = "Stendardo",
    duration = 3600.0,
    max_stacks = 3,
    attack_speed = 0.10,
    taken_from_players = -0.05,
    cleansable = false,
)]
pub struct Bannered {}
