// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Links to the documentation of the symbols of the standard library and the builtin library.
//!
//! The books of docs.mucad.org are next to each other in the folder of their version, e.g.
//! `v0.6.3/reference` and `v0.6.3/std`, so the links are relative to the page, which links,
//! and stay in its version:
//!
//! - `std::geo2d::Circle` links to its page in the book of the standard library,
//!   `std/geo2d/Circle.html`.
//! - `__mu::geo2d::Circle` links to its section in the page of its module in the builtin library
//!   of the language reference, `reference/builtin/geo2d.html#circle`.
//! - A keyword, e.g. `return`, links to its row in the tables of the keywords of the language
//!   reference, `reference/lex/keywords.html#keyword-return`.

use std::{collections::HashMap, path::Path};

use mucad_builtin::BuiltinLibrary;
use mucad_lang_resolve::{Library, SymbolDef, SymbolNodeExt};

use crate::LibraryDocGenerator;

/// The page of the tables of the keywords in the language reference, relative to the folder of
/// the version.
const KEYWORDS: &str = "reference/lex/keywords.html";

/// A symbol of the standard library or the builtin library, which has no documentation.
#[derive(Debug, Clone, PartialEq, thiserror::Error)]
#[error("Unknown library symbol `{0}`")]
pub struct UnknownSymbol(pub String);

/// The links of the symbols of the standard library and the builtin library.
pub struct SymbolLinks {
    /// The documentation of each symbol of the standard library, e.g. `std::geo2d::Circle`,
    /// relative to the folder of the version, e.g. `std/geo2d/Circle.html`.
    std: HashMap<String, String>,

    /// Links to the built-in library
    builtin: HashMap<String, String>,
}

impl SymbolLinks {
    /// The links of the symbols of the standard library `std` and of the builtin library.
    pub fn new(std: &Library, builtin: &BuiltinLibrary) -> Self {
        let std = std
            .root()
            .descendants()
            .filter(|symbol| symbol.is_public() || symbol.parent().is_none())
            .map(|symbol| (symbol.abs_path().to_string(), std_target(symbol)))
            .collect();
        let builtin = builtin
            .items()
            .filter_map(|(_, item)| {
                let path = item.info().name.to_string();
                builtin_target(&path).map(|link| (path, link))
            })
            .chain(std::iter::once((
                "__mu".to_string(),
                "reference/builtin/index.html".to_string(),
            )))
            .collect();

        Self { std, builtin }
    }

    /// The link to the documentation of the symbol `path`, e.g. `std::geo2d::Circle`, relative to
    /// the `page` of a book, e.g. `grammar/statements.md`.
    ///
    /// A keyword, e.g. `return`, links to its row in the tables of the keywords.
    ///
    /// `None`, if `path` is no keyword and no path of the standard library or the builtin
    /// library, e.g. `x` or code like `std::geo2d::Circle(radius = 1mm)`.
    pub fn link(&self, path: &str, page: &Path) -> Result<Option<String>, UnknownSymbol> {
        if !is_path(path) {
            return Ok(None);
        }
        if let Some(keyword) = crate::language::KeywordInfo::all().find(|info| info.name == path) {
            return Ok(Some(format!("{}{KEYWORDS}#{}", up(page), keyword.anchor())));
        }
        let target = match path.split("::").next() {
            Some("std") => self.std.get(path).cloned(),
            Some("__mu") => self.builtin.get(path).cloned(),
            _ => return Ok(None),
        };
        match target {
            Some(target) => Ok(Some(format!("{}{target}", up(page)))),
            None => Err(UnknownSymbol(path.to_string())),
        }
    }
}

/// Whether `text` is a path of identifiers, e.g. `std::geo2d::Circle` or `return`.
fn is_path(text: &str) -> bool {
    text.split("::").all(|id| {
        let mut chars = id.chars();
        chars
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
    })
}

/// The documentation of a symbol of the standard library, relative to the folder of the version:
///
/// - Modules and workbenches have their own page, e.g. `std/geo2d/Circle.html`.
/// - Functions are sections in the page of their module, e.g. `std/math/index.html#abs`.
/// - Constants and aliases are in a list in the page of their module, but an alias of a builtin
///   links to the builtin, e.g. `reference/builtin/list.html#count`.
fn std_target(symbol: mucad_lang_resolve::SymbolNodeRef<'_>) -> String {
    let page = |symbol| {
        let path = LibraryDocGenerator::symbol_path(symbol);
        // mdBook makes the `README.md` of a folder its `index.html`.
        let path = match path.file_name().is_some_and(|name| name == "README.md") {
            true => path.with_file_name("index.html"),
            false => path.with_extension("html"),
        };
        format!("std/{}", mucad_lang_markdown::display_path(&path))
    };
    let module_page = || symbol.parent().map(page).unwrap_or_else(|| page(symbol));
    let name = symbol
        .name()
        .map(|name| name.to_string())
        .unwrap_or_default();

    match symbol.def() {
        _ if LibraryDocGenerator::has_page(&symbol) => page(symbol),
        // The heading of a function is its name, whose anchor mdBook makes lowercase.
        SymbolDef::Function(_) => format!("{}#{}", module_page(), name.to_lowercase()),
        SymbolDef::Alias(alias) => match alias.path.symbol_id() {
            Some(mucad_lang_base::SymbolId::Builtin(id)) => {
                eprintln!("{}", BuiltinLibrary::new().get(*id).unwrap().info().name);
                return builtin_target(BuiltinLibrary::new().get(*id).unwrap().info().name)
                    .unwrap_or_else(|| format!("{}#aliases", module_page()));
            }
            _ => format!("{}#aliases", module_page()),
        },
        SymbolDef::Constant(_) => format!("{}#constants", module_page()),
        _ => module_page(),
    }
}

/// The documentation of a symbol of the builtin library, relative to the folder of the version:
/// `__mu` is the page of the builtin library, a module has its own page, e.g.
/// `reference/builtin/geo2d.html`, and an item is a section in the page of its module, e.g.
/// `reference/builtin/geo2d.html#circle`.
pub fn builtin_target(path: &str) -> Option<String> {
    if !path.starts_with("__mu") {
        return None;
    }

    let module = path.split("::").nth(1);
    let symbol = path.split("::").nth(2);

    Some(match (module, symbol) {
        (Some(module), Some(symbol)) => {
            format!(
                "reference/builtin/{module}.html#{symbol}",
                symbol = symbol.to_lowercase()
            )
        }
        (Some(module), None) => {
            format!("reference/builtin/{module}.html")
        }
        _ => "reference/builtin/index.html".into(),
    })
}

/// The way from the folder of the `page` of a book up to the folder of the version, e.g. `../../`
/// for `builtin/geo2d.md`.
pub fn up(page: &Path) -> String {
    "../".repeat(page.parent().map_or(0, |dir| dir.components().count()) + 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A builtin links to the page of its module, relative to the page.
    #[test]
    fn builtin_links() {
        assert_eq!(
            builtin_target("__mu::geo2d::Circle").as_deref(),
            Some("reference/builtin/geo2d.html#circle")
        );
        assert_eq!(
            builtin_target("__mu::math::PI").as_deref(),
            Some("reference/builtin/math.html#pi")
        );
        assert_eq!(
            builtin_target("__mu::core").as_deref(),
            Some("reference/builtin/core.html")
        );
        assert_eq!(
            builtin_target("__mu").as_deref(),
            Some("reference/builtin/index.html")
        );
    }

    /// The way up out of the folder of a page and out of its book.
    #[test]
    fn up_to_version() {
        assert_eq!(up(Path::new("README.md")), "../");
        assert_eq!(up(Path::new("builtin/geo2d.md")), "../../");
        assert_eq!(up(Path::new("a/b/c.md")), "../../../");
    }
}
