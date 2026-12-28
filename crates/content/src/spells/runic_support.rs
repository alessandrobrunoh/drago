macro_rules! runic_variants {
    ($kind:ty, $fire:expr, $stone:expr, $holy:expr) => {
        runic_variants!($kind, $fire, $stone, $holy, None, None, None, None);
    };
    // For the normal Q, which costs mana only when it heals.
    ($kind:ty, $fire:expr, $stone:expr, $holy:expr, holy_mana = $holy_mana:expr) => {
        runic_variants!(
            $kind, $fire, $stone, $holy, None, None, None, None, $holy_mana
        );
    };
    ($kind:ty, $fire:expr, $stone:expr, $holy:expr, $fire_trail:expr, $stone_trail:expr, $holy_trail:expr) => {
        runic_variants!(
            $kind,
            $fire,
            $stone,
            $holy,
            $fire_trail,
            $stone_trail,
            $holy_trail,
            None
        );
    };
    (
        $kind:ty,
        $fire:expr,
        $stone:expr,
        $holy:expr,
        $fire_trail:expr,
        $stone_trail:expr,
        $holy_trail:expr,
        $holy_trigger:expr
    ) => {
        runic_variants!(
            $kind,
            $fire,
            $stone,
            $holy,
            $fire_trail,
            $stone_trail,
            $holy_trail,
            $holy_trigger,
            <$kind as crate::Entry>::DEF.mana
        );
    };
    (
        $kind:ty,
        $fire:expr,
        $stone:expr,
        $holy:expr,
        $fire_trail:expr,
        $stone_trail:expr,
        $holy_trail:expr,
        $holy_trigger:expr,
        $holy_mana:expr
    ) => {
        impl $kind {
            pub const FIRE: crate::definition::SpellDef = {
                #[allow(unused_imports)]
                use crate::prelude::*;
                crate::definition::SpellDef::with_runic_effects(
                    *<Self as crate::Entry>::DEF,
                    crate::definition::Look::Fire,
                    $fire,
                    $fire_trail,
                    None,
                )
            };
            pub const STONE: crate::definition::SpellDef = {
                #[allow(unused_imports)]
                use crate::prelude::*;
                crate::definition::SpellDef::with_runic_effects(
                    *<Self as crate::Entry>::DEF,
                    crate::definition::Look::Stone,
                    $stone,
                    $stone_trail,
                    None,
                )
            };
            pub const HOLY: crate::definition::SpellDef = {
                #[allow(unused_imports)]
                use crate::prelude::*;
                crate::definition::SpellDef {
                    mana: $holy_mana,
                    ..crate::definition::SpellDef::with_runic_effects(
                        *<Self as crate::Entry>::DEF,
                        crate::definition::Look::Light,
                        $holy,
                        $holy_trail,
                        $holy_trigger,
                    )
                }
            };
        }
    };
}
pub(crate) use runic_variants;
