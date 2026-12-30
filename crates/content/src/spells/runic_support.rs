/// Gives a runic spell its variants: the steps with Fire, Stone, Holy and
/// Arcane, in this order.
///
/// Aim, timing and price are those of the spell. A rune that changes one of them
/// says so after the steps, with the names of the fields of `SpellDef`, in the
/// same order of runes: `holy { mana: 4.0 }, arcane { mana: 4.0 }`.
macro_rules! runic_variants {
    (@variant $kind:ty, $look:ident, $steps:expr $(, $field:ident: $value:expr)*) => {{
        #[allow(unused_imports)]
        use crate::prelude::*;
        let variant = crate::definition::SpellDef {
            look: crate::definition::Look::$look,
            steps: $steps,
            $($field: $value,)*
            ..*<$kind as crate::Entry>::DEF
        };
        variant.check();
        variant
    }};
    (
        $kind:ty,
        $fire:expr,
        $stone:expr,
        $holy:expr,
        $arcane:expr
        $(, fire { $($fire_field:ident: $fire_value:expr),+ $(,)? })?
        $(, stone { $($stone_field:ident: $stone_value:expr),+ $(,)? })?
        $(, holy { $($holy_field:ident: $holy_value:expr),+ $(,)? })?
        $(, arcane { $($arcane_field:ident: $arcane_value:expr),+ $(,)? })?
        $(,)?
    ) => {
        impl $kind {
            pub const FIRE: crate::definition::SpellDef = runic_variants!(
                @variant $kind, Fire, $fire $($(, $fire_field: $fire_value)+)?
            );
            pub const STONE: crate::definition::SpellDef = runic_variants!(
                @variant $kind, Stone, $stone $($(, $stone_field: $stone_value)+)?
            );
            pub const HOLY: crate::definition::SpellDef = runic_variants!(
                @variant $kind, Light, $holy $($(, $holy_field: $holy_value)+)?
            );
            pub const ARCANE: crate::definition::SpellDef = runic_variants!(
                @variant $kind, Arcane, $arcane $($(, $arcane_field: $arcane_value)+)?
            );
        }
    };
}
pub(crate) use runic_variants;
