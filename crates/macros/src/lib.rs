//! The attributes that turn a struct into something of the game.
//!
//! They work only inside `drago-content`, whose `build.rs` finds the structs and
//! writes the lists (`SpellId`, `ItemId` and so on) that name them.
//!
//! Every field goes in the definition of its family as it is written, with
//! these exceptions:
//!
//! * `key` is only for the lists;
//! * `spells` holds names of structs, or groups of them;
//! * lists do not need a `&`, and optional values do not need a `Some`;
//! * the values of a character, such as `health`, are collected in `stats`;
//! * `like` takes from another item everything that is not written;
//! * `source`, `gathers` and `recipe` know `Wood`, `Stone` and `Ore` as sources
//!   of materials. Any other name in a recipe is an item;
//! * `gives` holds the name of a status;
//! * `floors` holds the names of some maps, `boss` that of a character, `opens`
//!   that of a market, and `mobs` pairs like `('g', Goblin)`;
//! * `sells` holds pairs like `(Horse, 200)`, an item with its price;
//! * `loot` holds `drop(item, chance)` and `any_of(GROUP, chance)`, both with an
//!   optional `.times(least, most)`.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::{
    Error, Expr, ExprArray, ItemStruct, Lit, MetaNameValue, Result, Token, parse_macro_input,
    punctuated::Punctuated, spanned::Spanned,
};

type Fields = Punctuated<MetaNameValue, Token![,]>;

/// Fields of `Stats`.
const STATS: &[&str] = &[
    "health",
    "health_regen",
    "mana",
    "mana_regen",
    "damage",
    "healing",
    "physical_defence",
    "magic_defence",
    "speed",
    "attack_speed",
    "threat",
    "penetration",
];

/// Fields that hold a list.
const LISTS: &[&str] = &[
    "steps",
    "on_apply",
    "tick",
    "aura_tick",
    "immune_to",
    "even_while",
    "rows",
    "aliases",
];

/// Fields that can be missing, and are written without `Some`.
const OPTIONS: &[&str] = &[
    "school",
    "walk",
    "motion",
    "escalation",
    "recast",
    "toggle",
    "trail",
    "note",
    "attack",
    "slot",
    "tier",
    "needs_tool",
    "arrow_burst",
    "service",
];

/// Fields that hold a source of materials. Its names stay out of the prelude:
/// `Stone` is already the look of a spell.
const SOURCES: &[&str] = &["source", "gathers"];

struct Family {
    /// Type of the definition.
    def: &'static str,
    /// Constant with the values of the fields that are not written.
    base: &'static str,
    required: &'static [&'static str],
    /// Whether it has the values of a character.
    has_stats: bool,
}

/// Something to hold or wear: see `ItemDef`.
#[proc_macro_attribute]
pub fn item(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "ItemDef",
        base: "PLAIN",
        required: &["name", "slot", "spells", "weight"],
        has_stats: true,
    };
    entry(&family, fields, body)
}

/// A player-facing group for related items: see `CategoryDef`.
#[proc_macro_attribute]
pub fn category(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "CategoryDef",
        base: "PLAIN",
        required: &["name"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// A socketable rune and its loose item: see `RuneDef`.
#[proc_macro_attribute]
pub fn rune(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "RuneDef",
        base: "PLAIN",
        required: &["name", "item"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// Something that only serves to craft: see `ItemDef`.
#[proc_macro_attribute]
pub fn material(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "ItemDef",
        base: "MATERIAL",
        required: &["name", "weight"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// Something that is gone once used, and leaves a status: see `ItemDef`.
#[proc_macro_attribute]
pub fn consumable(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "ItemDef",
        base: "CONSUMABLE",
        required: &["name", "gives", "weight"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// Something to wear that gathers a material, and faster: see `ItemDef`.
#[proc_macro_attribute]
pub fn tool(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "ItemDef",
        base: "TOOL",
        required: &["name", "tier", "gathers", "weight"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// Somebody friendly who lives in the city: see `NpcDef`.
#[proc_macro_attribute]
pub fn npc(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "NpcDef",
        base: "PLAIN",
        required: &["name", "trade"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// A list of things that people sell to each other: see `MarketDef`.
#[proc_macro_attribute]
pub fn market(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "MarketDef",
        base: "PLAIN",
        required: &["name", "fee", "order_fee"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// A spell, whoever casts it: see `SpellDef`.
#[proc_macro_attribute]
pub fn spell(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "SpellDef",
        base: "PLAIN",
        required: &[
            "name",
            "mana",
            "cooldown",
            "cast_time",
            "targeting",
            "look",
            "steps",
        ],
        has_stats: false,
    };
    entry(&family, fields, body)
}

const STATUS: &[&str] = &["name", "duration"];

/// A status that helps who has it: see `StatusDef`.
#[proc_macro_attribute]
pub fn buff(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "StatusDef",
        base: "BUFF",
        required: STATUS,
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// A status that harms who has it: see `StatusDef`.
#[proc_macro_attribute]
pub fn debuff(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "StatusDef",
        base: "DEBUFF",
        required: STATUS,
        has_stats: false,
    };
    entry(&family, fields, body)
}

const ACTOR: &[&str] = &["name", "health", "mana", "damage", "speed"];

/// A character controlled by a person: see `ActorDef`.
#[proc_macro_attribute]
pub fn player(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "ActorDef",
        base: "PLAYER",
        required: ACTOR,
        has_stats: true,
    };
    entry(&family, fields, body)
}

/// A character controlled by the game: see `ActorDef`.
#[proc_macro_attribute]
pub fn enemy(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "ActorDef",
        base: "ENEMY",
        required: ACTOR,
        has_stats: true,
    };
    entry(&family, fields, body)
}

/// A place apart from the world, with a boss: see `DungeonDef`.
#[proc_macro_attribute]
pub fn dungeon(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "DungeonDef",
        base: "PLAIN",
        required: &["name", "hint", "floors", "boss"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// The plan of a floor of a dungeon with its enemies, drawn with letters: see
/// `MapDef`.
#[proc_macro_attribute]
pub fn map(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "MapDef",
        base: "PLAIN",
        required: &["rows", "mobs"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

/// Something to write in the chat after a `/`: see `CommandDef`.
#[proc_macro_attribute]
pub fn command(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "CommandDef",
        base: "PLAIN",
        required: &["usage", "help"],
        has_stats: false,
    };
    entry(&family, fields, body)
}

fn entry(family: &Family, fields: TokenStream, body: TokenStream) -> TokenStream {
    let fields = parse_macro_input!(fields with Fields::parse_terminated);
    let body = parse_macro_input!(body as ItemStruct);
    expand(family, &fields, &body)
        .unwrap_or_else(Error::into_compile_error)
        .into()
}

fn expand(family: &Family, fields: &Fields, body: &ItemStruct) -> Result<Tokens> {
    let name = &body.ident;
    check_key(fields, body)?;
    check_weight(fields)?;
    let model = find(fields, "like");
    // Whoever copies another entry finds there what is missing.
    let required = family.required.iter().filter(|_| model.is_none());
    for required in required {
        if find(fields, required).is_none() {
            return Err(Error::new_spanned(name, format!("missing `{required}`")));
        }
    }
    let def = format_ident!("{}", family.def);
    let base = match model {
        Some(model) => quote!((*<#model as crate::Entry>::DEF)),
        None => {
            let base = format_ident!("{}", family.base);
            quote!(crate::definition::#def::#base)
        }
    };

    let is_stat = |field: &MetaNameValue| {
        family.has_stats && STATS.iter().any(|stat| field.path.is_ident(stat))
    };
    let values = fields
        .iter()
        .filter(|field| !field.path.is_ident("key") && !is_stat(field))
        .map(|field| {
            let (path, value) = (&field.path, value(field, fields)?);
            Ok(quote!(#path: #value))
        })
        .collect::<Result<Vec<_>>>()?;
    let stats = family.has_stats.then(|| {
        let stats = fields.iter().filter(|field| is_stat(field)).map(|field| {
            let (path, value) = (&field.path, &field.value);
            quote!(#path: #value)
        });
        quote! {
            stats: crate::definition::Stats {
                #(#stats,)*
                ..#base.stats
            },
        }
    });
    Ok(quote! {
        #body

        impl crate::Entry for #name {
            type Def = crate::definition::#def;
            const DEF: &'static Self::Def = {
                #[allow(unused_imports)]
                use crate::prelude::*;
                // Some entries write every field.
                #[allow(clippy::needless_update)]
                const DEF: crate::definition::#def = crate::definition::#def {
                    #(#values,)*
                    #stats
                    ..#base
                };
                DEF.check();
                &DEF
            };
        }
    })
}

fn find<'a>(fields: &'a Fields, name: &str) -> Option<&'a Expr> {
    let field = fields.iter().find(|field| field.path.is_ident(name))?;
    Some(&field.value)
}

/// A weight of nothing would let a tab and a person carry without limit. What
/// is not written as a number is checked by the definition.
fn check_weight(fields: &Fields) -> Result<()> {
    let Some(value) = find(fields, "weight") else {
        return Ok(());
    };
    let is_heavy = match value {
        Expr::Lit(literal) => match &literal.lit {
            Lit::Float(number) => number.base10_parse::<f32>()? > 0.0,
            _ => false,
        },
        Expr::Unary(_) => false,
        _ => true,
    };
    if is_heavy {
        Ok(())
    } else {
        Err(Error::new(
            value.span(),
            "`weight` is in kilograms, greater than zero and with a point, such as `0.5`",
        ))
    }
}

/// The key goes in the saved games, so it must be simple and always there.
fn check_key(fields: &Fields, body: &ItemStruct) -> Result<()> {
    let Some(value) = find(fields, "key") else {
        return Err(Error::new_spanned(&body.ident, "missing `key`"));
    };
    let is_simple = |text: &str| {
        text.starts_with(|letter: char| letter.is_ascii_lowercase())
            && text.chars().all(|letter| {
                letter.is_ascii_lowercase() || letter.is_ascii_digit() || letter == '_'
            })
    };
    match value {
        Expr::Lit(literal) if matches!(&literal.lit, Lit::Str(text) if is_simple(&text.value())) => {
            Ok(())
        }
        _ => Err(Error::new(
            value.span(),
            "the key is a text of lowercase letters, digits and `_` that starts with a letter",
        )),
    }
}

fn value(field: &MetaNameValue, fields: &Fields) -> Result<Tokens> {
    let value = &field.value;
    let is_one_of = |names: &[&str]| names.iter().any(|name| field.path.is_ident(name));
    if is_one_of(LISTS) {
        return Ok(quote!(&#value));
    }
    if is_one_of(OPTIONS) {
        return Ok(quote!(Some(#value)));
    }
    if is_one_of(SOURCES) {
        return Ok(quote!(Some(crate::definition::Source::#value)));
    }
    if field.path.is_ident("like") {
        return Ok(quote!(Some(crate::ItemId::#value)));
    }
    if field.path.is_ident("gives") {
        return Ok(quote!(Some(crate::StatusId::#value)));
    }
    if field.path.is_ident("category") {
        return Ok(quote!(Some(crate::CategoryId::#value)));
    }
    if field.path.is_ident("item") {
        return Ok(quote!(crate::ItemId::#value));
    }
    if field.path.is_ident("recipe") {
        return recipe(value);
    }
    if field.path.is_ident("floors") {
        let Expr::Array(list) = value else {
            return Err(Error::new_spanned(value, "expected a list of maps"));
        };
        let maps = list.elems.iter();
        return Ok(quote!(&[#(crate::MapId::#maps),*]));
    }
    if field.path.is_ident("boss") {
        return Ok(quote!(crate::ActorKind::#value));
    }
    if field.path.is_ident("opens") {
        return Ok(quote!(Some(crate::MarketId::#value)));
    }
    if field.path.is_ident("mobs") {
        return mobs(value);
    }
    if field.path.is_ident("sells") {
        return sells(value);
    }
    if field.path.is_ident("loot") {
        return loot(value);
    }
    if !field.path.is_ident("spells") {
        return Ok(quote!(#value));
    }
    let Expr::Array(list) = value else {
        return Err(Error::new_spanned(value, "expected a list of spells"));
    };
    // Only items have a slot, and the player chooses inside each group. Whoever
    // copies another item may not write the slot.
    if find(fields, "slot").is_none() && find(fields, "like").is_none() {
        return Ok(names(list));
    }
    let groups: Option<Vec<_>> = list
        .elems
        .iter()
        .map(|group| match group {
            Expr::Array(group) => Some(names(group)),
            _ => None,
        })
        .collect();
    Ok(match groups {
        Some(groups) => quote!(&[#(#groups),*]),
        // Names without groups are one group.
        None => {
            let group = names(list);
            quote!(&[#group])
        }
    })
}

/// `[(Ore, 8), (DragonScale, 5)]` as a list of `Ingredient`.
fn recipe(value: &Expr) -> Result<Tokens> {
    let wrong = |at: &Expr| Error::new_spanned(at, "expected a list like `[(Ore, 8), (Wood, 2)]`");
    let Expr::Array(list) = value else {
        return Err(wrong(value));
    };
    let ingredients = list
        .elems
        .iter()
        .map(|ingredient| {
            let Expr::Tuple(pair) = ingredient else {
                return Err(wrong(ingredient));
            };
            let (Some(Expr::Path(what)), Some(count), 2) =
                (pair.elems.first(), pair.elems.last(), pair.elems.len())
            else {
                return Err(wrong(ingredient));
            };
            let is_source = ["Wood", "Stone", "Ore"]
                .iter()
                .any(|name| what.path.is_ident(name));
            let need = if is_source {
                quote!(Raw(crate::definition::Source::#what))
            } else {
                quote!(Exact(crate::ItemId::#what))
            };
            Ok(quote! {
                crate::definition::Ingredient {
                    need: crate::definition::Need::#need,
                    count: #count,
                }
            })
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(quote!(&[#(#ingredients),*]))
}

/// `[('g', Goblin), ('s', Shaman)]` with the names as entries of `ActorKind`.
fn mobs(value: &Expr) -> Result<Tokens> {
    let wrong = |at: &Expr| Error::new_spanned(at, "expected a list like `[('g', Goblin)]`");
    let Expr::Array(list) = value else {
        return Err(wrong(value));
    };
    let mobs = list
        .elems
        .iter()
        .map(|mob| {
            let Expr::Tuple(pair) = mob else {
                return Err(wrong(mob));
            };
            let (Some(letter), Some(Expr::Path(kind)), 2) =
                (pair.elems.first(), pair.elems.last(), pair.elems.len())
            else {
                return Err(wrong(mob));
            };
            Ok(quote!((#letter, crate::ActorKind::#kind)))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(quote!(&[#(#mobs),*]))
}

/// `[(Horse, 200)]` with the names as entries of `ItemId`.
fn sells(value: &Expr) -> Result<Tokens> {
    let wrong = |at: &Expr| Error::new_spanned(at, "expected a list like `[(Horse, 200)]`");
    let Expr::Array(list) = value else {
        return Err(wrong(value));
    };
    let goods = list
        .elems
        .iter()
        .map(|good| {
            let Expr::Tuple(pair) = good else {
                return Err(wrong(good));
            };
            let (Some(Expr::Path(item)), Some(price), 2) =
                (pair.elems.first(), pair.elems.last(), pair.elems.len())
            else {
                return Err(wrong(good));
            };
            Ok(quote!((crate::ItemId::#item, #price)))
        })
        .collect::<Result<Vec<_>>>()?;
    Ok(quote!(&[#(#goods),*]))
}

/// `[drop(Horse, 1.0), any_of(PLATE, 15.0)]` as a list of `Loot`.
fn loot(value: &Expr) -> Result<Tokens> {
    let Expr::Array(list) = value else {
        return Err(Error::new_spanned(value, "expected a list of `drop`"));
    };
    let drops = list.elems.iter().map(drop_of).collect::<Result<Vec<_>>>()?;
    Ok(quote!(&[#(#drops),*]))
}

fn drop_of(value: &Expr) -> Result<Tokens> {
    let wrong = || {
        Error::new_spanned(
            value,
            "expected `drop(item, chance)` or `any_of(GROUP, chance)`, with or without \
             `.times(least, most)`",
        )
    };
    match value {
        Expr::MethodCall(call) => {
            let (drop, method, values) = (drop_of(&call.receiver)?, &call.method, &call.args);
            Ok(quote!(#drop.#method(#values)))
        }
        Expr::Call(call) => {
            let (Expr::Path(kind), Some(Expr::Path(what)), Some(chance), 2) = (
                &*call.func,
                call.args.first(),
                call.args.last(),
                call.args.len(),
            ) else {
                return Err(wrong());
            };
            if kind.path.is_ident("drop") {
                Ok(quote!(any_of(&[crate::ItemId::#what], #chance)))
            } else if kind.path.is_ident("any_of") {
                Ok(quote!(any_of(&crate::ItemId::#what, #chance)))
            } else {
                Err(wrong())
            }
        }
        _ => Err(wrong()),
    }
}

/// Names of structs as entries of `SpellId`.
fn names(list: &ExprArray) -> Tokens {
    let spells = list.elems.iter();
    quote!(&[#(crate::SpellId::#spells),*])
}

#[cfg(test)]
mod tests {
    use super::*;
    use syn::parse::Parser;

    fn error_of(fields: Tokens) -> Option<String> {
        let fields = Fields::parse_terminated.parse2(fields).expect("fields");
        let body = syn::parse_quote!(
            struct Thing {}
        );
        let family = Family {
            def: "ItemDef",
            base: "MATERIAL",
            required: &["name", "weight"],
            has_stats: false,
        };
        expand(&family, &fields, &body)
            .err()
            .map(|error| error.to_string())
    }

    #[test]
    fn an_item_needs_a_weight_greater_than_zero() {
        let without = error_of(quote!(key = "thing", name = "Cosa"));
        assert_eq!(without.as_deref(), Some("missing `weight`"));
        for weight in [quote!(0.0), quote!(-1.0), quote!(2)] {
            let error = error_of(quote!(key = "thing", name = "Cosa", weight = #weight));
            assert!(error.expect("refused").starts_with("`weight`"));
        }
        assert_eq!(
            error_of(quote!(key = "thing", name = "Cosa", weight = 0.5)),
            None
        );
    }

    #[test]
    fn a_copy_takes_the_weight_of_what_it_copies() {
        assert_eq!(error_of(quote!(key = "thing", like = Other)), None);
    }
}
