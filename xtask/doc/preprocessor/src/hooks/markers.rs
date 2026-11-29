// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hook, which replaces markers by the Markdown of named hooks, e.g. a table of keywords.

use mdbook_preprocessor::errors::Result;
use mucad_docgen::Identifier;

use super::{Hook, builtin_markdown};

/// A hook with a name, whose Markdown replaces its marker, e.g. `keywords` of
/// `<!-- mucad:keywords -->`.
pub struct NamedHook {
    pub name: &'static str,
    pub markdown: fn() -> String,
}

/// Replace the markers `<!-- mucad:name -->` by the Markdown of the hooks of the names, and the
/// markers of the builtin library, e.g. `<!-- mucad:__mu::geo2d -->`, see [`builtin_markdown`].
///
/// The marker of an unknown name is kept with a warning, e.g. of a planned hook, other comments
/// starting with `mucad:` are kept, e.g. `<!-- mucad://docs/tutorials -> … -->`.
pub struct Markers(pub Vec<NamedHook>);

impl Markers {
    /// The start of a marker, e.g. `<!-- mucad:keywords -->`.
    const MARKER_START: &str = "<!-- mucad:";

    /// The end of a marker.
    const MARKER_END: &str = "-->";
}

impl Hook for Markers {
    fn run(&self, content: &str, _page: &std::path::Path) -> Result<String> {
        let mut markdown = String::with_capacity(content.len());
        let mut rest = content;
        while let Some(start) = rest.find(Self::MARKER_START) {
            let after = &rest[start + Self::MARKER_START.len()..];
            let Some(end) = after.find(Self::MARKER_END) else {
                break;
            };
            let name = after[..end].trim();
            let marker_end = start + Self::MARKER_START.len() + end + Self::MARKER_END.len();

            let hook = self.0.iter().find(|hook| hook.name == name);
            match hook
                .map(|hook| Ok((hook.markdown)()))
                .or_else(|| builtin_markdown(name))
            {
                Some(hook_markdown) => {
                    markdown.push_str(&rest[..start]);
                    markdown.push_str(hook_markdown?.trim_end());
                    rest = &rest[marker_end..];
                }
                None => {
                    use std::str::FromStr;
                    if let Ok(id) = Identifier::from_str(name) {
                        eprintln!("Warning: Unknown hook `{id}`, its marker is kept");
                    }
                    markdown.push_str(&rest[..marker_end]);
                    rest = &rest[marker_end..];
                }
            }
        }
        markdown.push_str(rest);
        Ok(markdown)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn markers() -> Markers {
        Markers(vec![NamedHook {
            name: "answer",
            markdown: || "| 42 |\n".into(),
        }])
    }

    #[test]
    fn replaced_markers() {
        assert_eq!(
            markers()
                .run(
                    "# A\n\n<!-- mucad:answer -->",
                    std::path::Path::new("README.md")
                )
                .expect("Markdown"),
            "# A\n\n| 42 |"
        );
    }

    /// The markers of the builtin library are its modules, an unknown module is an error.
    #[test]
    fn builtin_markers() {
        let markdown = markers()
            .run("<!-- mucad:__mu -->", std::path::Path::new("README.md"))
            .expect("Markdown");
        assert!(markdown.contains("[`__mu::geo2d`](geo2d.md)"), "{markdown}");
        let markdown = markers()
            .run(
                "<!-- mucad:__mu::geo2d -->",
                std::path::Path::new("README.md"),
            )
            .expect("Markdown");
        assert!(markdown.starts_with("# `__mu::geo2d`"), "{markdown}");
        assert!(
            markers()
                .run(
                    "<!-- mucad:__mu::unknown -->",
                    std::path::Path::new("README.md")
                )
                .is_err()
        );
    }

    #[test]
    fn other_comments() {
        let markdown =
            "<!-- TODO: Write this section. -->\n<!-- mucad://docs/tutorials -> url -->\n";
        assert_eq!(
            markers()
                .run(markdown, std::path::Path::new("README.md"))
                .expect("Markdown"),
            markdown
        );
    }

    #[test]
    fn unknown_hook() {
        let markdown = "<!-- mucad:question() -->\n";
        assert_eq!(
            markers()
                .run(markdown, std::path::Path::new("README.md"))
                .expect("Markdown"),
            markdown
        );
    }
}
