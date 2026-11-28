// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Tests for the mdbook generators.

use std::path::Path;

use mucad_docgen::{GenerateDoc, LibraryDocGenerator, language};
use mucad_lang_markdown::MdBook;
use mucad_lang_resolve::ResolveContext;

/// Display of a markdown file of the book.
fn md_file(mdbook: &MdBook, path: &str) -> String {
    mdbook
        .md_files
        .get(Path::new(path))
        .unwrap_or_else(|| panic!("No file `{path}` in {:?}", mdbook.md_files.keys()))
        .to_string()
}

/// The pages of the builtin modules have the documentation of their items, the list of the
/// modules links to the pages.
#[test]
fn builtin_modules() {
    let modules = language::builtin::modules().to_string();
    assert!(
        modules.starts_with("- [`__mu::core`](core.md)"),
        "{modules}"
    );
    assert!(modules.contains("- [`__mu::geo2d`](geo2d.md)"), "{modules}");

    let geo2d = language::builtin::module("__mu::geo2d")
        .expect("A module")
        .to_string();
    assert!(
        geo2d.starts_with(
            "# `__mu::geo2d`
"
        ),
        "{geo2d}"
    );
    assert!(geo2d.contains("\n## `Circle`\n"), "{geo2d}");
    assert!(geo2d.contains("A circle with a radius."), "{geo2d}");

    let core = language::builtin::module("__mu::core")
        .expect("A module")
        .to_string();
    assert!(
        core.contains("> `__mu::core::add(lhs: Any, rhs: Any) -> Any`"),
        "{core}"
    );
    assert!(language::builtin::module("__mu::unknown").is_none());
}

#[test]
fn library_mdbook() {
    let mut ctx = ResolveContext::new();
    let (lib, issues) =
        mucad_lang_resolve::resolve("tests/test_cases/doc_lib.mu", &mut ctx).expect("No error");
    assert!(!issues.has_errors(), "{issues:?}");

    let mdbook = LibraryDocGenerator::new(&lib)
        .generate_doc()
        .expect("No error");

    let mut files: Vec<_> = mdbook
        .md_files
        .keys()
        .map(mucad_lang_markdown::display_path)
        .collect();
    files.sort();
    assert_eq!(
        files,
        [
            "Disc.md",
            "README.md",
            "Raise.md",
            "SUMMARY.md",
            "sub/Plate.md",
            "sub/README.md"
        ]
    );

    let summary = md_file(&mdbook, "SUMMARY.md");
    assert_eq!(
        summary,
        r#"# Summary

- [`Library`]()
  - [`doc_lib`](README.md)
    - [`sub`](sub/README.md)
      - [`Plate`](sub/Plate.md)
    - [`Disc`](Disc.md)
    - [`Raise`](Raise.md)
"#
    );

    let readme = md_file(&mdbook, "README.md");
    assert!(
        readme.contains("## Sub-modules\n\n- [`sub`](./sub): A sub module.\n"),
        "{readme}"
    );
    assert!(
        readme.contains("## Sketches\n\n- [`Disc`](./Disc.md): A disc with a radius.\n"),
        "{readme}"
    );
    assert!(
        readme.contains("## Operations\n\n- [`Raise`](./Raise.md): Extrude a disc.\n"),
        "{readme}"
    );
    assert!(
        readme.contains("## Constants\n\n- `R` = `4mm`\n"),
        "{readme}"
    );
}

/// The stability of a symbol is shown above its documentation and behind its name in lists,
/// like in the Rust docs. The initializers and properties of a workbench are documented with
/// their stability, the first initializer with the parameters of the workbench.
#[test]
fn library_mdbook_stability() {
    let mut ctx = ResolveContext::new();
    let (lib, issues) = mucad_lang_resolve::resolve("tests/test_cases/stability_lib.mu", &mut ctx)
        .expect("No error");
    assert!(!issues.has_errors(), "{issues:?}");

    let mdbook = LibraryDocGenerator::new(&lib)
        .generate_doc()
        .expect("No error");
    let readme = md_file(&mdbook, "README.md");
    assert!(
        readme.contains("- [`Gear`](./Gear.md) 🔬 *Experimental*: An experimental sketch.\n"),
        "{readme}"
    );
    assert!(
        readme.contains(
            "### f\n\n> 👎 Deprecated since 0.5.0, will be removed in 0.7.0: Use `g()` instead\n\n\
             The old function.\n"
        ),
        "{readme}"
    );
    assert!(readme.contains("### g\n\nThe new function.\n"), "{readme}");
    assert!(
        readme.contains("- `OLD` = `1` 👎 *Deprecated*\n"),
        "{readme}"
    );

    assert_eq!(
        md_file(&mdbook, "Gear.md"),
        "# Gear\n\n\
         > 🔬 This is an experimental API, which may change or be removed in any version.\n\
         >\n\
         > Introduced in 0.6.0\n\n\
         An experimental sketch.\n\n\
         ## Initializers\n\n\
         ### `Gear(radius: Length, teeth: Integer = 12)`\n\n\
         ### `Gear(diameter: Length, teeth: Integer = 12)`\n\n\
         With the diameter instead of the radius.\n\n\
         ### `Gear(r: Length)`\n\n\
         > 👎 Deprecated: Use `radius`\n\n\
         With the old name of the radius.\n\n\
         ## Properties\n\n\
         ### `outer_radius: Length`\n\n\
         The radius of the tips of the teeth.\n\n\
         ### `size`\n\n\
         > 👎 Deprecated: Use `outer_radius`\n\n\
         The size of the gear.\n"
    );
}

/// The examples of a folder are pages with their code below the README, a Markdown file next
/// to an example describes it, sub-folders with a README are chapters, other ones are skipped.
#[test]
fn examples_mdbook() {
    let dir = std::env::temp_dir().join("mucad-docgen-test-examples");
    let _ = std::fs::remove_dir_all(&dir);
    let write = |path: &str, text: &str| {
        let path = dir.join(path);
        std::fs::create_dir_all(path.parent().expect("A folder")).expect("A folder");
        std::fs::write(path, text).expect("A file");
    };
    write("README.md", "# Examples\n\nSome examples.\n");
    write("disc.mu", "std::geo2d::Circle(r = 1mm);\n");
    write("disc.md", "# A disc\n\nA small disc.\n");
    write("parts/README.md", "# Parts\n");
    write("parts/my-cube.mu", "std::geo3d::Cube(1mm);\n");
    write("other/cube.mu", "std::geo3d::Cube(1mm);\n");

    let mdbook = mucad_docgen::ExamplesDocGenerator::new(&dir)
        .generate_doc()
        .expect("No error");
    std::fs::remove_dir_all(&dir).expect("Clean up");

    assert_eq!(
        md_file(&mdbook, "SUMMARY.md"),
        "# Summary\n\n- [Examples](README.md)\n  - [A disc](disc.md)\n  \
         - [Parts](parts/README.md)\n    - [my-cube](parts/my-cube.md)\n"
    );
    let disc = md_file(&mdbook, "disc.md");
    assert!(disc.starts_with("# A disc\n"), "{disc}");
    assert!(disc.contains("A small disc."), "{disc}");
    assert!(
        disc.contains("```mu,disc\nstd::geo2d::Circle(r = 1mm);\n```"),
        "{disc}"
    );
    assert!(md_file(&mdbook, "parts/my-cube.md").contains("```mu,my_cube\n"));
    assert_eq!(mdbook.config.title(), Some("Examples"));
}
