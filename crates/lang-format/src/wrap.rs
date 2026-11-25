// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The wrapping of line comments into the maximal width.
//!
//! A comment behind code continues at its column on the next lines, e.g.:
//!
//! ```mu
//! x = 1; // A comment behind code, which is too long for one line,
//!        // continues at its column.
//! ```
//!
//! Other comments are formatted as Markdown, see [`MarkdownFormatter`], in the width behind
//! their indentation and prefix: their µcad code blocks are formatted, and the texts of their
//! paragraphs and list items are reflowed, if a line of a text is too long.

use crate::{
    FormatConfig,
    layout::Line,
    markdown::{MarkdownFormatter, wrap_words},
};

/// The prefixes of line comments, longest first.
const PREFIXES: [&str; 3] = ["///", "//!", "//"];

/// Consecutive lines, which are wrapped together: a line with a comment behind code and the
/// line comments, which continue it, or line comments with the same prefix and indentation, or
/// another line.
pub struct CommentBlock {
    lines: Vec<Line>,
}

impl CommentBlock {
    /// Split lines into blocks.
    pub fn split(lines: Vec<Line>) -> Vec<Self> {
        let mut blocks: Vec<Self> = Vec::new();
        for line in lines {
            match blocks.last_mut() {
                Some(block) if block.continues(&line) => block.lines.push(line),
                _ => blocks.push(Self { lines: vec![line] }),
            }
        }
        blocks
    }

    /// Whether a line continues the block.
    fn continues(&self, line: &Line) -> bool {
        let first = &self.lines[0];
        match self.prefix() {
            _ if first.trailing_line_comment().is_some() => line.continues_comment(),
            Some(prefix) => {
                line.indent() == first.indent()
                    && line
                        .full_comment()
                        .is_some_and(|text| split_comment(text).0 == prefix)
            }
            None => false,
        }
    }

    /// The prefix of the line comments, e.g. `///`, unless the block starts with code.
    fn prefix(&self) -> Option<&'static str> {
        self.lines[0]
            .full_comment()
            .map(|text| split_comment(text).0)
    }

    /// The lines with the comment behind code on one line, which joins the line comments
    /// continuing it, so that the code is aligned like without them.
    pub fn joined(self) -> Vec<Line> {
        let mut lines = self.lines.into_iter();
        let Some(mut first) = lines.next() else {
            return Vec::new();
        };
        let Some((_, text)) = first.trailing_line_comment() else {
            return std::iter::once(first).chain(lines).collect();
        };

        let mut text = text.to_string();
        for line in lines {
            let content = split_comment(line.full_comment().unwrap_or_default()).1;
            text = format!("{text} {content}");
        }
        first.set_trailing_line_comment(&text);
        vec![first]
    }

    /// The lines with their comments formatted into the maximal width.
    pub fn wrap(self, config: &FormatConfig) -> Vec<Line> {
        match self.prefix() {
            Some(prefix) => self.format_markdown(prefix, config),
            None => self
                .joined()
                .into_iter()
                .flat_map(|line| wrap_trailing_comment(line, config.max_width))
                .collect(),
        }
    }

    /// Format the texts of the line comments as Markdown in the width behind their
    /// indentation and prefix, e.g. `/// `. The lines stay as they are, if the Markdown is
    /// formatted already, or if the formatter fails.
    fn format_markdown(self, prefix: &str, config: &FormatConfig) -> Vec<Line> {
        let indent = self.lines[0].indent();
        let markdown = self
            .lines
            .iter()
            .map(|line| split_comment(line.full_comment().unwrap_or_default()).1)
            .collect::<Vec<_>>()
            .join("\n");
        let formatter = MarkdownFormatter {
            max_width: config.max_width.saturating_sub(indent + prefix.len() + 1),
            ..config.into()
        };
        match formatter.format_md(&markdown) {
            Ok(formatted) if formatted != markdown => formatted
                .split('\n')
                .map(|content| comment_line(indent, prefix, content))
                .collect(),
            _ => self.lines,
        }
    }
}

/// A line with a comment behind code, which continues at its column on the next lines, if the
/// line is too long.
fn wrap_trailing_comment(mut line: Line, max_width: usize) -> Vec<Line> {
    let Some((column, text)) = line
        .trailing_line_comment()
        .filter(|_| line.width() > max_width)
    else {
        return vec![line];
    };
    // The text behind `// `.
    let width = max_width.saturating_sub(column + 3);
    let mut contents = wrap_words(split_comment(text).1.split_whitespace(), width).into_iter();
    line.set_trailing_line_comment(&comment("//", &contents.next().unwrap_or_default()));
    std::iter::once(line)
        .chain(contents.map(|content| comment_line(column, "//", &content)))
        .collect()
}

/// The prefix of a line comment, e.g. `///`, and the text behind it and a space.
fn split_comment(text: &str) -> (&'static str, &str) {
    let prefix = PREFIXES
        .into_iter()
        .find(|prefix| text.starts_with(prefix))
        .unwrap_or("//");
    let content = &text[prefix.len()..];
    (prefix, content.strip_prefix(' ').unwrap_or(content))
}

/// A line comment, e.g. `/// text`, or only its prefix without a text.
fn comment(prefix: &str, content: &str) -> String {
    match content.is_empty() {
        true => prefix.to_string(),
        false => format!("{prefix} {content}"),
    }
}

/// A line of a line comment at an indentation.
fn comment_line(indent: usize, prefix: &str, content: &str) -> Line {
    let mut line = Line::new(indent);
    line.push_str(&comment(prefix, content));
    line
}
