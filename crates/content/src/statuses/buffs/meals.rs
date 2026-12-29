use drago_macros::buff;

// Foods. Only one at a time: the last one takes the place of the others. They
// stay for the next visit, but not after a death.

/// Mushroom soup.
#[buff(
    key = "soup_fed",
    name = "Zuppa di Funghi",
    duration = 1200.0,
    max_health = 0.08,
    cleansable = false,
    persist_logout = true,
    meal = true
)]
pub struct SoupFed {}

/// The stew of the hunter.
#[buff(
    key = "stew_fed",
    name = "Stufato del Cacciatore",
    duration = 1200.0,
    dealt = 0.06,
    cleansable = false,
    persist_logout = true,
    meal = true
)]
pub struct StewFed {}

/// Frost bread.
#[buff(
    key = "bread_fed",
    name = "Pane di Brina",
    duration = 1200.0,
    mana_regen = 0.1,
    cleansable = false,
    persist_logout = true,
    meal = true
)]
pub struct BreadFed {}
