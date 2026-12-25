//! The attributes that turn a struct into something of the game.
//!
//! They work only inside `drago-content`, whose `build.rs` finds the structs and
//! writes the lists (`SpellId`, `ItemId` and so on) that name them.
//!
//! Every field goes in the definition of its family as it is written, with
//! three exceptions: `key` is only for the lists, `spells` holds names of
//! structs, and `steps` does not need a `&`.

use proc_macro::TokenStream;
use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::{
    Error, Expr, ItemStruct, Lit, MetaNameValue, Result, Token, parse_macro_input,
    punctuated::Punctuated, spanned::Spanned,
};

type Fields = Punctuated<MetaNameValue, Token![,]>;

struct Family {
    /// Type of the definition.
    def: &'static str,
    /// Constant with the values of the fields that are not written.
    base: &'static str,
    required: &'static [&'static str],
}

/// Something to hold or wear: see `ItemDef`.
#[proc_macro_attribute]
pub fn item(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "ItemDef",
        base: "PLAIN",
        required: &["name", "slot", "spells"],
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
            "cooldown",
            "cast_time",
            "targeting",
            "look",
            "steps",
        ],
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
    };
    entry(&family, fields, body)
}

/// A status that harms who has it, and that can be cleansed: see `StatusDef`.
#[proc_macro_attribute]
pub fn debuff(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "StatusDef",
        base: "DEBUFF",
        required: STATUS,
    };
    entry(&family, fields, body)
}

const ACTOR: &[&str] = &["name", "health", "power", "speed"];

/// A character controlled by a person: see `ActorDef`.
#[proc_macro_attribute]
pub fn player(fields: TokenStream, body: TokenStream) -> TokenStream {
    let family = Family {
        def: "ActorDef",
        base: "PLAYER",
        required: ACTOR,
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
    for required in family.required {
        if find(fields, required).is_none() {
            return Err(Error::new_spanned(name, format!("missing `{required}`")));
        }
    }
    let def = format_ident!("{}", family.def);
    let base = format_ident!("{}", family.base);
    let values = fields
        .iter()
        .filter(|field| !field.path.is_ident("key"))
        .map(|field| {
            let (path, value) = (&field.path, value(field, fields)?);
            Ok(quote!(#path: #value))
        })
        .collect::<Result<Vec<_>>>()?;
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
                    ..crate::definition::#def::#base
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

/// The key goes in the saved games, so it must be simple and always there.
fn check_key(fields: &Fields, body: &ItemStruct) -> Result<()> {
    let Some(value) = find(fields, "key") else {
        return Err(Error::new_spanned(&body.ident, "missing `key`"));
    };
    let is_simple = |text: &str| {
        !text.is_empty()
            && text
                .chars()
                .all(|letter| letter.is_ascii_lowercase() || letter == '_')
    };
    match value {
        Expr::Lit(literal) if matches!(&literal.lit, Lit::Str(text) if is_simple(&text.value())) => {
            Ok(())
        }
        _ => Err(Error::new(
            value.span(),
            "the key is a text of lowercase letters and `_`",
        )),
    }
}

fn value(field: &MetaNameValue, fields: &Fields) -> Result<Tokens> {
    let value = &field.value;
    if field.path.is_ident("steps") {
        return Ok(quote!(&#value));
    }
    if !field.path.is_ident("spells") {
        return Ok(quote!(#value));
    }
    let Expr::Array(list) = value else {
        return Err(Error::new_spanned(value, "expected a list of spells"));
    };
    let spells = list.elems.iter();
    let spells = quote!(&[#(crate::SpellId::#spells),*]);
    // Only items have a slot, which decides how many spells they give.
    Ok(match find(fields, "slot") {
        Some(slot) => quote!(crate::definition::ItemSpells::new(#slot, #spells)),
        None => spells,
    })
}
