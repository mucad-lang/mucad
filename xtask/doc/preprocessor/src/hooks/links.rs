// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hook, which links the code spans of library symbols and keywords to their documentation.

use std::{path::Path, sync::OnceLock};

use mdbook_preprocessor::errors::{Error, Result};
use mucad_docgen::links::SymbolLinks;
use mucad_lang_markdown::pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};

use super::Hook;

/// Replace the code spans of the symbols of the standard library and the builtin library and of
/// the keywords, e.g. `` `std::geo2d::Circle` ``, `` `__mu::core::add` `` or `` `return` ``, by
/// links to their documentation, `<a href="…"><code>std::geo2d::Circle</code></a>`, see
/// [`SymbolLinks`].
///
/// Code spans in links, images and headings stay as they are, an unknown library symbol is an
/// error.
#[derive(Default)]
pub struct Links {
    /// The links of the standard library, which is loaded, when it is needed first.
    links: OnceLock<std::result::Result<SymbolLinks, String>>,
}

impl Links {
    /// The standard library of the repository.
    const STD: &str = concat!(env!("CARGO_MANIFEST_DIR"), "/../../../crates/std/lib/std");

    /// The links of the standard library.
    fn links(&self) -> Result<&SymbolLinks> {
        self.links
            .get_or_init(|| {
                let mut ctx = mucad_lang_resolve::ResolveContext::new();
                let (id, _) = ctx
                    .load_external_library(Self::STD)
                    .map_err(|err| format!("Cannot load the standard library: {err:?}"))?;
                ctx.lib_cache()
                    .with_read(|cache| cache.get(&id))
                    .map(|std| SymbolLinks::new(&std, &mucad_builtin::BuiltinLibrary::new()))
                    .ok_or_else(|| "Cannot load the standard library".to_string())
            })
            .as_ref()
            .map_err(|err| Error::msg(err.clone()))
    }
}

impl Hook for Links {
    fn run(&self, content: &str, page: &Path) -> Result<String> {
        let mut markdown = String::with_capacity(content.len());
        // The end of the Markdown, which has been copied.
        let mut copied = 0;
        // The depth of links, images and headings, whose code spans stay as they are.
        let mut depth = 0;

        let mut link = None;

        let options = Options::ENABLE_TABLES
            | Options::ENABLE_FOOTNOTES
            | Options::ENABLE_STRIKETHROUGH
            | Options::ENABLE_TASKLISTS
            | Options::ENABLE_HEADING_ATTRIBUTES;
        for (event, range) in Parser::new_ext(content, options).into_offset_iter() {
            match event {
                Event::Start(Tag::Link { dest_url, .. }) => {
                    link = Some(dest_url.to_string());
                    depth += 1
                }
                Event::End(TagEnd::Link | TagEnd::Image | TagEnd::Heading(_)) => {
                    link = None;
                    depth -= 1
                }
                Event::Code(code) if let Some(link) = &link => {
                    let link = self
                        .links()?
                        .link(&link, page)
                        .map_err(|err| Error::msg(format!("{err} in `{}`", page.display())))?;
                    if let Some(href) = link {
                        markdown.push_str(&content[copied..range.start]);
                        // A path has no characters to escape.
                        markdown.push_str(&format!(r#"<a href="{href}"><code>{code}</code></a>"#));
                        copied = range.end;
                    }
                }
                Event::Code(code) if depth == 0 => {
                    let link = self
                        .links()?
                        .link(&code, page)
                        .map_err(|err| Error::msg(format!("{err} in `{}`", page.display())))?;
                    if let Some(href) = link {
                        markdown.push_str(&content[copied..range.start]);
                        // A path has no characters to escape.
                        markdown.push_str(&format!(r#"<a href="{href}"><code>{code}</code></a>"#));
                        copied = range.end;
                    }
                }
                _ => {}
            }
        }
        markdown.push_str(&content[copied..]);
        Ok(markdown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(markdown: &str, page: &str) -> Result<String> {
        Links::default().run(markdown, Path::new(page))
    }

    /// Library symbols and keywords link to their documentation, relative to the page.
    #[test]
    fn links() {
        assert_eq!(
            run(
                "A `std::geo2d::Circle` or `__mu::geo2d::Circle`.",
                "grammar/a.md"
            )
            .unwrap(),
            r#"A <a href="../../std/geo2d/Circle.html"><code>std::geo2d::Circle</code></a> or <a href="../../reference/builtin/geo2d.html#circle"><code>__mu::geo2d::Circle</code></a>."#
        );
        assert_eq!(
            run("| `return` | x |\n|-|-|\n| `fn` | y |", "README.md").unwrap(),
            "| <a href=\"../reference/lex/keywords.html#keyword-return\"><code>return</code></a> | x |\n\
             |-|-|\n\
             | <a href=\"../reference/lex/keywords.html#keyword-fn\"><code>fn</code></a> | y |"
        );
    }

    /// Code, which is no path, code blocks, links and headings stay as they are.
    #[test]
    fn unchanged() {
        let markdown = "# The `return` statement\n\n\
            `x`, `std::geo2d::Circle(radius = 1mm)` and [`std::geo2d::Circle`](circle.md).\n\n\
            ```mu\nreturn std::geo2d::Circle;\n```\n";
        assert_eq!(run(markdown, "README.md").unwrap(), markdown);
    }

    /// An unknown library symbol is an error with the page.
    #[test]
    fn unknown() {
        let err = run("`std::geo2d::Unknown`", "a/b.md").unwrap_err();
        assert_eq!(
            err.to_string(),
            "Unknown library symbol `std::geo2d::Unknown` in `a/b.md`"
        );
    }
}
