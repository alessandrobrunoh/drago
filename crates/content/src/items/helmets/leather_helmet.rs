use drago_macros::item;

#[item(
    key = "leather_helmet",
    name = "Elmo di cuoio",
    slot = Helmet,
    health = 50.0,
    power = 0.05,
    spells = [Purify, WarCry],
)]
pub struct LeatherHelmet {}
