// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tests for the links of the symbols of the standard library and the builtin library.

use std::path::Path;

use mucad_builtin::BuiltinLibrary;
use mucad_docgen::links::{SymbolLinks, UnknownSymbol};
use mucad_lang_resolve::ResolveContext;

/// The links of the standard library of the repository.
fn links() -> SymbolLinks {
    let mut ctx = ResolveContext::new();
    let (id, _) = ctx
        .load_external_library("../std/lib/std")
        .expect("The standard library");
    let std = ctx
        .lib_cache()
        .with_read(|cache| cache.get(&id))
        .expect("The standard library");
    SymbolLinks::new(&std, &BuiltinLibrary::new())
}

/// The link of `path` from the page `page`.
fn link(links: &SymbolLinks, path: &str, page: &str) -> Option<String> {
    links.link(path, Path::new(page)).expect("A known symbol")
}

#[test]
fn std_links() {
    let links = links();
    let page = "grammar/statements.md";
    // Modules are the `index.html` of their folder, workbenches have their own page.
    assert_eq!(
        link(&links, "std", page).as_deref(),
        Some("../../std/index.html")
    );
    assert_eq!(
        link(&links, "std::geo2d", page).as_deref(),
        Some("../../std/geo2d/index.html")
    );
    assert_eq!(
        link(&links, "std::geo2d::Circle", page).as_deref(),
        Some("../../std/geo2d/Circle.html")
    );
    // Functions are sections of the page of their module.
    assert_eq!(
        link(&links, "std::math::smoothstep", "README.md").as_deref(),
        Some("../std/math/index.html#smoothstep")
    );
    // An alias of a builtin links to the builtin.
    assert_eq!(
        link(&links, "std::list::count", "README.md").as_deref(),
        Some("../reference/builtin/list.html#count")
    );
}

#[test]
fn builtin_links() {
    let links = links();
    assert_eq!(
        link(&links, "__mu::geo2d::Circle", "builtin/geo2d.md").as_deref(),
        Some("../../reference/builtin/geo2d.html#circle")
    );
    assert_eq!(
        link(&links, "__mu", "README.md").as_deref(),
        Some("../reference/builtin/index.html")
    );
}

/// A keyword links to its row in the tables of the keywords, also a reserved one.
#[test]
fn keyword_links() {
    let links = links();
    assert_eq!(
        link(&links, "return", "grammar/statements.md").as_deref(),
        Some("../../reference/lex/keywords.html#keyword-return")
    );
    assert_eq!(
        link(&links, "fn", "README.md").as_deref(),
        Some("../reference/lex/keywords.html#keyword-fn")
    );
    assert_eq!(
        link(&links, "unit", "README.md").as_deref(),
        Some("../reference/lex/keywords.html#keyword-unit")
    );
    // A keyword with more is no keyword.
    assert_eq!(link(&links, "return x", "README.md"), None);
}

/// Other paths are no library symbols, unknown library symbols are errors.
#[test]
fn other_and_unknown() {
    let links = links();
    assert_eq!(link(&links, "a::b", "README.md"), None);
    // Code with a library symbol is no path.
    assert_eq!(
        link(&links, "__mu::geo2d::Circle(radius: Length)", "README.md"),
        None
    );
    assert_eq!(link(&links, "std::", "README.md"), None);
    assert_eq!(
        links.link("std::geo2d::Unknown", Path::new("README.md")),
        Err(UnknownSymbol("std::geo2d::Unknown".into()))
    );
    assert_eq!(
        links.link("__mu::unknown", Path::new("README.md")),
        Err(UnknownSymbol("__mu::unknown".into()))
    );
}
