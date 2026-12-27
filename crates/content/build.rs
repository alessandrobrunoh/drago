//! Writes the lists of everything declared with the attributes of `drago-macros`.
//!
//! It reads the text of the files, so an entry cannot be made by another macro
//! or depend on a `#[cfg]`.

use std::{
    collections::BTreeMap,
    env, fs,
    path::{Path, PathBuf},
};

use proc_macro2::TokenStream as Tokens;
use quote::{format_ident, quote};
use syn::{Expr, ExprLit, Ident, Item, Lit, Meta, MetaNameValue, Token, punctuated::Punctuated};

struct Family {
    /// Folder of `src` with the entries.
    folder: &'static str,
    /// List to write, and type of its definitions.
    id: &'static str,
    def: &'static str,
    attributes: &'static [&'static str],
    is_component: bool,
}

const FAMILIES: [Family; 11] = [
    Family {
        folder: "spells",
        id: "SpellId",
        def: "SpellDef",
        attributes: &["spell"],
        is_component: false,
    },
    Family {
        folder: "statuses",
        id: "StatusId",
        def: "StatusDef",
        attributes: &["buff", "debuff"],
        is_component: false,
    },
    Family {
        folder: "items",
        id: "ItemId",
        def: "ItemDef",
        attributes: &["item", "material", "tool", "consumable"],
        is_component: false,
    },
    Family {
        folder: "categories",
        id: "CategoryId",
        def: "CategoryDef",
        attributes: &["category"],
        is_component: false,
    },
    Family {
        folder: "runes",
        id: "Rune",
        def: "RuneDef",
        attributes: &["rune"],
        is_component: false,
    },
    Family {
        folder: "npcs",
        id: "NpcId",
        def: "NpcDef",
        attributes: &["npc"],
        is_component: false,
    },
    Family {
        folder: "markets",
        id: "MarketId",
        def: "MarketDef",
        attributes: &["market"],
        is_component: false,
    },
    Family {
        folder: "actors",
        id: "ActorKind",
        def: "ActorDef",
        attributes: &["player", "enemy"],
        is_component: true,
    },
    // A dungeon is in the `mod.rs` of its folder, next to the files of its maps.
    Family {
        folder: "dungeons",
        id: "DungeonId",
        def: "DungeonDef",
        attributes: &["dungeon"],
        is_component: false,
    },
    Family {
        folder: "dungeons",
        id: "MapId",
        def: "MapDef",
        attributes: &["map"],
        is_component: false,
    },
    Family {
        folder: "commands",
        id: "CommandId",
        def: "CommandDef",
        attributes: &["command"],
        is_component: false,
    },
];

/// By key.
type Entries = BTreeMap<String, Entry>;

/// A struct with an attribute.
struct Entry {
    name: Ident,
    path: syn::Path,
    /// Whether it says what its `Action` does.
    has_note: bool,
    /// Whether there is an `impl Action` for it in the same file.
    has_action: bool,
    /// Other names of a command.
    aliases: Vec<String>,
}

fn main() {
    let mut output = String::new();
    for family in &FAMILIES {
        println!("cargo::rerun-if-changed=src/{}", family.folder);
        let mut entries = Entries::new();
        for file in files(&Path::new("src").join(family.folder)) {
            scan(&file, family.attributes, &mut entries);
        }
        output += &list(family, &entries);
        match family.id {
            "SpellId" => output += &actions(&entries),
            "StatusId" => output += &doses(&entries),
            "CommandId" => check_names(&entries),
            _ => {}
        }
    }
    let target = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("catalog.rs");
    fs::write(target, output).unwrap();
}

/// One word cannot ask for two commands.
fn check_names(entries: &Entries) {
    let mut owners = BTreeMap::new();
    for (key, entry) in entries {
        for name in std::iter::once(key).chain(&entry.aliases) {
            if let Some(other) = owners.insert(name, key) {
                println!("cargo::error=the commands `{other}` and `{key}` are both `/{name}`");
            }
        }
    }
}

/// Connects each spell to the code that goes with it.
fn actions(entries: &Entries) -> String {
    for (key, entry) in entries {
        match (entry.has_note, entry.has_action) {
            (true, false) => println!(
                "cargo::error=the spell `{key}` has a `note` but no `impl Action` in its file"
            ),
            (false, true) => println!(
                "cargo::error=the spell `{key}` has an `impl Action`: tell the player what it \
                 does with a `note`"
            ),
            _ => {}
        }
    }
    let special = entries.values().filter(|entry| entry.has_action);
    let arms = special.map(|Entry { name, path, .. }| quote!(Self::#name => Some(&#path {})));
    quote! {
        impl SpellId {
            /// What the spell does besides its steps.
            pub fn action(self) -> Option<&'static dyn crate::definition::Action> {
                #[allow(unreachable_patterns)]
                match self {
                    #(#arms,)*
                    _ => None,
                }
            }
        }
    }
    .to_string()
}

/// Every status as a value that the spells can change: `Burning.lasting(6.0)`.
fn doses(entries: &Entries) -> String {
    let consts = entries.values().map(|Entry { name, path, .. }| {
        quote! {
            pub const #name: crate::definition::Dose =
                crate::definition::Dose::new(<#path as crate::Entry>::DEF);
        }
    });
    quote! {
        /// Every status with its own values, ready for a spell to change them.
        #[allow(non_upper_case_globals)]
        pub mod doses { #(#consts)* }
    }
    .to_string()
}

/// The enum of a family, in alphabetical order of key.
fn list(family: &Family, entries: &Entries) -> String {
    let (id, def) = (
        format_ident!("{}", family.id),
        format_ident!("{}", family.def),
    );
    let component = family
        .is_component
        .then(|| quote!(#[derive(bevy::prelude::Component)]));
    let keys = entries.keys();
    let keys = quote!(#(#keys),*);
    let names: Vec<_> = entries.values().map(|entry| &entry.name).collect();
    let paths = entries.values().map(|entry| &entry.path);
    let count = names.len();
    let title = format!(
        "Everything in `src/{}`, in alphabetical order of key.",
        family.folder
    );
    let extra = match family.id {
        "SpellId" => spell_helpers(entries),
        "ItemId" => item_helpers(entries),
        "Rune" => rune_helpers(entries),
        _ => quote!(),
    };
    quote! {
        #[doc = #title]
        #component
        #[derive(
            Clone, Copy, Debug, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize,
        )]
        #[repr(u16)]
        pub enum #id { #(#names),* }

        impl #id {
            pub const ALL: [Self; #count] = [#(Self::#names),*];
            const KEYS: [&'static str; #count] = [#keys];

            pub const fn def(self) -> &'static crate::definition::#def {
                match self { #(Self::#names => <#paths as crate::Entry>::DEF),* }
            }

            /// Name used in saved games. It must never change, even if the entry does.
            pub const fn key(self) -> &'static str {
                Self::KEYS[self as usize]
            }

            pub fn from_key(key: &str) -> Option<Self> {
                Self::KEYS.binary_search(&key).ok().map(|index| Self::ALL[index])
            }
        }

        #extra
    }
    .to_string()
}

/// Helpers for the runic spell family. The spell's ordinary definition is the
/// no-rune fallback; each runic spell type supplies its three rune variants.
fn spell_helpers(entries: &Entries) -> Tokens {
    let runic: Vec<_> = entries
        .values()
        .filter(|entry| entry.name.to_string().starts_with("Runic"))
        .collect();
    let names = runic.iter().map(|entry| &entry.name);
    let fire = runic.iter().map(|entry| {
        let name = &entry.name;
        let path = &entry.path;
        quote!((Self::#name, Some(crate::Rune::Fire)) => &#path::FIRE)
    });
    let stone = runic.iter().map(|entry| {
        let name = &entry.name;
        let path = &entry.path;
        quote!((Self::#name, Some(crate::Rune::Stone)) => &#path::STONE)
    });
    let holy = runic.iter().map(|entry| {
        let name = &entry.name;
        let path = &entry.path;
        quote!((Self::#name, Some(crate::Rune::Holy)) => &#path::HOLY)
    });
    quote! {
        impl SpellId {
            /// Whether this spell is part of the runic weapon catalog.
            pub const fn is_runic(self) -> bool {
                matches!(self, #(Self::#names)|*)
            }

            /// The maximum number of targets for a runic spell, or zero when
            /// this is not a runic spell.
            pub const fn runic_cap(self) -> usize {
                if self.is_runic() { self.def().max_targets } else { 0 }
            }

            /// Returns this spell's plain or rune-specific definition.
            pub const fn runic_def(self, rune: Option<crate::Rune>) -> &'static crate::definition::SpellDef {
                match (self, rune) {
                    #(#fire,)*
                    #(#stone,)*
                    #(#holy,)*
                    _ => self.def(),
                }
            }
        }
    }
}

/// Connects rune variants to the loose items they represent.
fn rune_helpers(entries: &Entries) -> Tokens {
    let items = entries.values().map(|entry| {
        let name = &entry.name;
        let path = &entry.path;
        quote!(Self::#name => <#path as crate::Entry>::DEF.item)
    });
    quote! {
        impl Rune {
            /// The loose item for this rune.
            pub const fn item(self) -> crate::ItemId {
                match self { #(#items,)* }
            }

            /// Finds a rune from its loose item, never from a runic weapon.
            pub fn from_item(item: crate::ItemId) -> Option<Self> {
                Self::ALL.into_iter().find(|rune| rune.item() == item)
            }
        }
    }
}

/// Whether an item is one of the weapons that accepts a rune. Loose runes are
/// deliberately excluded.
fn item_helpers(entries: &Entries) -> Tokens {
    let runic: Vec<_> = entries
        .values()
        .filter(|entry| entry.name.to_string().starts_with("Runic"))
        .collect();
    let names = runic.iter().map(|entry| &entry.name);
    quote! {
        impl ItemId {
            /// Whether this is a runic weapon (not a loose rune item).
            pub const fn is_runic(self) -> bool {
                matches!(self, #(Self::#names)|*)
            }
        }
    }
}

fn files(folder: &Path) -> Vec<PathBuf> {
    let mut found = Vec::new();
    for entry in fs::read_dir(folder).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            found.extend(files(&path));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            found.push(path);
        }
    }
    found.sort();
    found
}

fn scan(file: &Path, attributes: &[&str], entries: &mut Entries) {
    // A file with a mistake is left to the compiler, whose message is better.
    let Ok(parsed) = syn::parse_file(&fs::read_to_string(file).unwrap()) else {
        return;
    };
    let module = file.with_extension("");
    let mut module: Vec<_> = module
        .iter()
        .skip(1)
        .map(|part| part.to_str().unwrap())
        .collect();
    if module.last() == Some(&"mod") {
        module.pop();
    }
    let with_action: Vec<Ident> = parsed.items.iter().filter_map(owner_of_action).collect();
    for item in parsed.items {
        let Item::Struct(item) = item else { continue };
        for attribute in &item.attrs {
            let Meta::List(list) = &attribute.meta else {
                continue;
            };
            if !attributes.iter().any(|name| list.path.is_ident(name)) {
                continue;
            }
            // Without a key it is the attribute that complains.
            let fields =
                list.parse_args_with(Punctuated::<MetaNameValue, Token![,]>::parse_terminated);
            let Some(key) = fields.iter().flatten().find_map(key) else {
                continue;
            };
            check_modules(&module);
            let path = format!("crate::{}::{}", module.join("::"), item.ident);
            let entry = Entry {
                path: syn::parse_str(&path).unwrap(),
                has_note: fields
                    .iter()
                    .flatten()
                    .any(|field| field.path.is_ident("note")),
                has_action: with_action.contains(&item.ident),
                aliases: fields.iter().flatten().flat_map(aliases).collect(),
                name: item.ident.clone(),
            };
            if entries.insert(key.clone(), entry).is_some() {
                println!(
                    "cargo::error=the key `{key}` in {} is already used",
                    file.display()
                );
            }
        }
    }
}

/// The struct of an `impl Action for ...`.
fn owner_of_action(item: &Item) -> Option<Ident> {
    let Item::Impl(block) = item else { return None };
    let (_, of, _) = block.trait_.as_ref()?;
    let syn::Type::Path(owner) = &*block.self_ty else {
        return None;
    };
    (of.segments.last()?.ident == "Action")
        .then(|| owner.path.get_ident().cloned())
        .flatten()
}

fn key(field: &MetaNameValue) -> Option<String> {
    text(&field.value).filter(|_| field.path.is_ident("key"))
}

fn aliases(field: &MetaNameValue) -> Vec<String> {
    match &field.value {
        Expr::Array(list) if field.path.is_ident("aliases") => {
            list.elems.iter().filter_map(text).collect()
        }
        _ => Vec::new(),
    }
}

fn text(value: &Expr) -> Option<String> {
    match value {
        Expr::Lit(ExprLit {
            lit: Lit::Str(text),
            ..
        }) => Some(text.value()),
        _ => None,
    }
}

/// Every folder must name what it contains, or the compiler does not see it.
fn check_modules(module: &[&str]) {
    for depth in 1..module.len() {
        let parent = module[..depth].join("/");
        let (parent, line) = (
            format!("src/{parent}/mod.rs"),
            format!("pub mod {};", module[depth]),
        );
        let text = fs::read_to_string(&parent).unwrap_or_default();
        if !text.lines().any(|other| other.trim() == line) {
            println!("cargo::error=`{line}` is missing in crates/content/{parent}");
        }
    }
}
