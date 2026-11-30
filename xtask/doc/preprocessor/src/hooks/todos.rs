// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hook, which replaces the TODO comments of unfinished chapters by a note.

use std::path::Path;

use mdbook_preprocessor::errors::Result;
use mucad_lang_markdown::pulldown_cmark::{Event, Parser};

use super::Hook;

/// Replace the comments `<!-- TODO -->` and `<!-- TODO:INCOMPLETE -->` in their own lines, in any
/// case, by a note, that the chapter is still under development.
///
/// Other comments stay as they are, e.g. `<!-- TODO: Write this section. -->`.
pub struct Todos;

impl Todos {
    /// The note of a chapter under development, an admonition of mdBook.
    pub const NOTE: &str = "> [!IMPORTANT]\n\
        > This chapter is still under development. Some sections may be incomplete or subject \
        to change.\n";

    /// Whether `html` is a TODO comment of an unfinished chapter, e.g. `<!-- todo:incomplete -->`.
    fn is_todo(html: &str) -> bool {
        let Some(comment) = html
            .trim()
            .strip_prefix("<!--")
            .and_then(|html| html.strip_suffix("-->"))
        else {
            return false;
        };
        let comment: String = comment.split_whitespace().collect();
        comment.eq_ignore_ascii_case("TODO") || comment.eq_ignore_ascii_case("TODO:INCOMPLETE")
    }
}

impl Hook for Todos {
    fn run(&self, content: &str, _page: &Path) -> Result<String> {
        let mut markdown = String::with_capacity(content.len());
        // The end of the Markdown, which has been copied.
        let mut copied = 0;

        // An HTML block of the comment, not a comment in a paragraph or a code block.
        for (event, range) in Parser::new(content).into_offset_iter() {
            if let Event::Html(html) = event
                && Self::is_todo(&html)
            {
                markdown.push_str(&content[copied..range.start]);
                markdown.push_str(Self::NOTE);
                copied = range.end;
            }
        }
        markdown.push_str(&content[copied..]);
        Ok(markdown)
    }
}
