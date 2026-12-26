//! Why a service of the city on runes and wear says no.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum ServiceRefusal {
    NoGold,
    FullBag,
    /// The rune or the item is not where the person says.
    NoItem,
    /// Only runic weapons take a rune, and only one that has it can change it.
    WrongWeapon,
    /// Below 15% a rune would break at once: repair first.
    TooWorn,
    /// There is nothing to repair.
    NotWorn,
    /// The new rune is the one already on the weapon, and it works.
    SameRune,
    /// Who offers the service is not close enough.
    TooFar,
    Fighting,
    /// In the saddle.
    Mounted,
}

impl ServiceRefusal {
    /// As the player reads it.
    pub const fn message(self) -> &'static str {
        match self {
            Self::NoGold => "Non hai abbastanza Gold",
            Self::FullBag => "La borsa è piena",
            Self::NoItem => "Quello che hai scelto non è più lì",
            Self::WrongWeapon => "Serve un'arma runica che ha già una runa",
            Self::TooWorn => "Arma sotto il 15%: falla riparare prima da Martino",
            Self::NotWorn => "Non c'è niente da riparare",
            Self::SameRune => "L'arma ha già questa runa",
            Self::TooFar => "Sei troppo lontano",
            Self::Fighting => "Non puoi mentre combatti",
            Self::Mounted => "Scendi dalla sella",
        }
    }
}
