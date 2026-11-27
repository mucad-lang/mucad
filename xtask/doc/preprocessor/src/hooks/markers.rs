// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hook, which replaces markers by the Markdown of named hooks, e.g. a table of keywords.

use mdbook_preprocessor::errors::Result;

use super::Hook;

/// The start of a marker, e.g. `<!-- mucad:keywords -->`.
const MARKER_START: &str = "<!-- mucad:";

/// The end of a marker.
const MARKER_END: &str = "-->";

/// A hook with a name, whose Markdown replaces its marker, e.g. `keywords` of
/// `<!-- mucad:keywords -->`.
pub struct NamedHook {
    pub name: &'static str,
    pub markdown: fn() -> String,
}

/// Replace the markers `<!-- mucad:name -->` by the Markdown of the hooks of the names, also
/// written `<!-- mucad:name() -->`. The marker of an unknown name is kept with a warning, e.g.
/// of a planned hook, other comments starting with `mucad:` are kept, e.g.
/// `<!-- mucad://docs/tutorials -> … -->`.
pub struct Markers(pub Vec<NamedHook>);

impl Hook for Markers {
    fn run(&self, content: &str) -> Result<String> {
        let mut markdown = String::with_capacity(content.len());
        let mut rest = content;
        while let Some(start) = rest.find(MARKER_START) {
            let after = &rest[start + MARKER_START.len()..];
            let Some(end) = after.find(MARKER_END) else {
                break;
            };
            let name = after[..end].trim();
            let name = name.strip_suffix("()").unwrap_or(name);
            let marker_end = start + MARKER_START.len() + end + MARKER_END.len();
            let hook = self.0.iter().find(|hook| hook.name == name);
            let Some(hook) = hook.filter(|_| is_identifier(name)) else {
                if is_identifier(name) {
                    eprintln!("Warning: Unknown hook `{name}`, its marker is kept");
                }
                markdown.push_str(&rest[..marker_end]);
                rest = &rest[marker_end..];
                continue;
            };
            markdown.push_str(&rest[..start]);
            markdown.push_str((hook.markdown)().trim_end());
            rest = &rest[marker_end..];
        }
        markdown.push_str(rest);
        Ok(markdown)
    }
}

/// Whether `name` is the name of a hook, an identifier like `reserved_keywords`.
fn is_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    chars
        .next()
        .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && chars.all(|c| c.is_ascii_alphanumeric() || c == '_')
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
                .run("# A\n\n<!-- mucad:answer -->\n\n<!-- mucad:answer() -->\n")
                .expect("Markdown"),
            "# A\n\n| 42 |\n\n| 42 |\n"
        );
    }

    #[test]
    fn other_comments() {
        let markdown =
            "<!-- TODO: Write this section. -->\n<!-- mucad://docs/tutorials -> url -->\n";
        assert_eq!(markers().run(markdown).expect("Markdown"), markdown);
    }

    #[test]
    fn unknown_hook() {
        let markdown = "<!-- mucad:question() -->\n";
        assert_eq!(markers().run(markdown).expect("Markdown"), markdown);
    }
}
