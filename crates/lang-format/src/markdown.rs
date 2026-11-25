// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The formatting of Markdown, e.g. of a documentation or of the comments of µcad code.
//!
//! The µcad code blocks are formatted, unless they have the flag `no_format`, e.g.
//! ```` ```mu?no_format ````. Code, which cannot be parsed, is kept, e.g. an example of a syntax
//! error.
//!
//! The texts of paragraphs and list items are reflowed into the maximal width, if a line of a
//! text is too long. Other blocks are kept as they are, e.g. other code blocks, headings,
//! tables, block quotes and HTML.

use std::ops::Range;

use mucad_lang_markdown::{
    CodeBlockHeader,
    pulldown_cmark::{CodeBlockKind, Event, Options, Parser, Tag, TagEnd},
};

use crate::{FormatConfig, FormatError, format};

/// The flag of a µcad code block, which is not formatted, e.g. ```` ```mu?no_format ````.
pub const NO_FORMAT: &str = "no_format";

/// The formatter of Markdown.
#[derive(Debug, Clone)]
pub struct MarkdownFormatter {
    /// The maximal width of the lines of the texts and of the code blocks, e.g. less in an
    /// indented comment.
    pub max_width: usize,
    /// The width of an indentation in the code blocks.
    pub indent_width: usize,
}

impl Default for MarkdownFormatter {
    fn default() -> Self {
        (&FormatConfig::default()).into()
    }
}

impl From<&FormatConfig> for MarkdownFormatter {
    fn from(config: &FormatConfig) -> Self {
        Self {
            max_width: config.max_width,
            indent_width: config.indent_width,
        }
    }
}

impl MarkdownFormatter {
    /// Format the µcad code blocks of `md` and wrap its texts, which are too long.
    ///
    /// Fails only, if the formatter writes invalid code, see [`FormatError::InvalidFormat`].
    pub fn format_md(&self, md: &str) -> Result<String, FormatError> {
        let md = self.format_code_blocks(md)?;
        Ok(self.wrap_texts(&md))
    }

    /// The settings of the formatter of the code blocks.
    fn code_config(&self) -> FormatConfig {
        FormatConfig {
            max_width: self.max_width,
            indent_width: self.indent_width,
        }
    }

    /// Format the µcad code blocks, the rest of the Markdown stays as it is.
    fn format_code_blocks(&self, md: &str) -> Result<String, FormatError> {
        let mut formatted = String::with_capacity(md.len());
        // The end of the Markdown, which has been copied.
        let mut copied = 0;
        // The range and the code of the current µcad code block.
        let mut block: Option<(Range<usize>, String)> = None;

        for (event, range) in Parser::new_ext(md, Options::ENABLE_TABLES).into_offset_iter() {
            match event {
                Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info))) if formats(&info) => {
                    block = Some((range, String::new()));
                }
                Event::Text(text) => {
                    if let Some((_, code)) = &mut block {
                        code.push_str(&text);
                    }
                }
                Event::End(TagEnd::CodeBlock) => {
                    let Some((range, code)) = block.take() else {
                        continue;
                    };
                    let (Some(content), Some(code)) =
                        (content_range(md, &range), self.format_code(&code)?)
                    else {
                        continue;
                    };
                    formatted.push_str(&md[copied..content.start]);
                    formatted.push_str(&indent(&code, &line_prefix(md, range.start)));
                    copied = content.end;
                }
                _ => {}
            }
        }
        formatted.push_str(&md[copied..]);
        Ok(formatted)
    }

    /// The formatted code, `None` for code, which cannot be parsed.
    fn format_code(&self, code: &str) -> Result<Option<String>, FormatError> {
        match format(code, &self.code_config()) {
            Ok(formatted) => Ok(Some(formatted.source.code().to_string())),
            Err(FormatError::Parse(_)) => Ok(None),
            Err(err) => Err(err),
        }
    }

    /// Reflow the texts, which have a line, which is too long.
    ///
    /// The first line of a text keeps what is in front of it, e.g. the marker of a list item,
    /// the other lines are indented by its width. What follows a text on its last line is kept,
    /// e.g. a hard line break.
    fn wrap_texts(&self, md: &str) -> String {
        let lines: Vec<&str> = md.split('\n').collect();
        // The offsets of the lines in the Markdown.
        let starts: Vec<usize> = lines
            .iter()
            .scan(0, |start, line| {
                let offset = *start;
                *start += line.len() + 1;
                Some(offset)
            })
            .collect();
        let line_of = |offset: usize| starts.partition_point(|&start| start <= offset) - 1;
        let too_long = |line: &&str| line.chars().count() > self.max_width;

        let mut wrapped: Vec<Option<Vec<String>>> = lines
            .iter()
            .map(|line| Some(vec![line.to_string()]))
            .collect();
        for text in texts(md) {
            let (first, last) = (line_of(text.start), line_of(text.end.saturating_sub(1)));
            if !lines[first..=last].iter().any(too_long) {
                continue;
            }

            let head = &md[starts[first]..text.start];
            let head_width = head.chars().count();
            let tail = &md[text.end..starts[last] + lines[last].len()];
            let words = words(&md[text]);
            let mut text_lines: Vec<String> = wrap_words(
                words.iter().map(String::as_str),
                self.max_width.saturating_sub(head_width),
            )
            .into_iter()
            .enumerate()
            .map(|(i, words)| match i {
                0 => format!("{head}{words}"),
                _ => format!("{}{words}", " ".repeat(head_width)),
            })
            .collect();
            if let Some(line) = text_lines.last_mut() {
                line.push_str(tail);
            }
            wrapped[first] = Some(text_lines);
            wrapped[first + 1..=last].fill(None);
        }
        wrapped
            .into_iter()
            .flatten()
            .flatten()
            .collect::<Vec<_>>()
            .join("\n")
    }
}

/// Whether a code block with the info string `info` is formatted: µcad code without the flag
/// `no_format`.
fn formats(info: &str) -> bool {
    CodeBlockHeader::is_mucad(info)
        && info
            .parse::<CodeBlockHeader>()
            .is_ok_and(|header| !header.has(NO_FORMAT))
}

/// The range of the code of a fenced code block between its fences, `None` without a closing
/// fence, e.g. of a code block at the end of a document.
fn content_range(md: &str, block: &Range<usize>) -> Option<Range<usize>> {
    let text = &md[block.clone()];
    let start = block.start + text.find('\n')? + 1;
    let text = text.trim_end_matches('\n');
    let last_line = text.rfind('\n')? + 1;
    let fence = text[last_line..].trim_start_matches(|c: char| c.is_whitespace() || c == '>');
    (fence.starts_with("```") || fence.starts_with("~~~"))
        .then_some(start..block.start + last_line)
        .filter(|content| content.start <= content.end)
}

/// The prefix of the lines of a code block, whose opening fence is at `offset`, e.g. `> ` in a
/// block quote or two spaces in a list item.
fn line_prefix(md: &str, offset: usize) -> String {
    let line_start = md[..offset].rfind('\n').map_or(0, |i| i + 1);
    let line = &md[line_start..];
    let fence = line.find(['`', '~']).unwrap_or(0);
    line[..fence]
        .chars()
        .map(|c| if c == '>' { '>' } else { ' ' })
        .collect()
}

/// The lines of `code` behind `prefix`, each with a line break.
fn indent(code: &str, prefix: &str) -> String {
    code.trim_end_matches('\n')
        .lines()
        .map(|line| format!("{}\n", format!("{prefix}{line}").trim_end()))
        .collect()
}

/// The words of a text, which are wrapped: separated by whitespace, but not inside inline code
/// or the text of a link, e.g. `` `a b` `` or `[Range Lists](range.md)`, whose whitespace
/// becomes one space.
fn words(text: &str) -> Vec<String> {
    let mut words = Vec::new();
    let mut word = String::new();
    // Whether the text is inside inline code, and how deep inside the brackets of links.
    let (mut code, mut link) = (false, 0usize);
    for c in text.chars() {
        match c {
            '`' => code = !code,
            '[' if !code => link += 1,
            ']' if !code => link = link.saturating_sub(1),
            _ => {}
        }
        match c.is_whitespace() {
            true if code || link > 0 => {
                if !word.ends_with(' ') {
                    word.push(' ');
                }
            }
            true => words.extend((!word.is_empty()).then(|| std::mem::take(&mut word))),
            false => word.push(c),
        }
    }
    words.extend((!word.is_empty()).then_some(word));
    words
}

/// Words wrapped into lines of a width, each line with at least one word.
pub(crate) fn wrap_words<'a>(
    words: impl IntoIterator<Item = &'a str>,
    width: usize,
) -> Vec<String> {
    let mut lines: Vec<String> = Vec::new();
    for word in words {
        match lines.last_mut() {
            Some(line) if line.chars().count() + 1 + word.chars().count() <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_string()),
        }
    }
    lines
}

/// The ranges of the texts in Markdown, which can be wrapped, e.g. of a paragraph or of a list
/// item, but not of a heading, a table, a block quote or a code block.
///
/// A text ends at a hard line break, which is kept.
fn texts(markdown: &str) -> Vec<Range<usize>> {
    let inline = |event: &Event| match event {
        Event::Text(_)
        | Event::Code(_)
        | Event::InlineMath(_)
        | Event::InlineHtml(_)
        | Event::FootnoteReference(_)
        | Event::SoftBreak => true,
        Event::Start(tag) => matches!(
            tag,
            Tag::Emphasis
                | Tag::Strong
                | Tag::Strikethrough
                | Tag::Superscript
                | Tag::Subscript
                | Tag::Link { .. }
                | Tag::Image { .. }
        ),
        Event::End(tag) => matches!(
            tag,
            TagEnd::Emphasis
                | TagEnd::Strong
                | TagEnd::Strikethrough
                | TagEnd::Superscript
                | TagEnd::Subscript
                | TagEnd::Link
                | TagEnd::Image
        ),
        _ => false,
    };
    let kept = |tag: &TagEnd| {
        matches!(
            tag,
            TagEnd::Heading(_)
                | TagEnd::BlockQuote(_)
                | TagEnd::CodeBlock
                | TagEnd::HtmlBlock
                | TagEnd::Table
        )
    };

    let mut texts = Vec::new();
    let mut text: Option<Range<usize>> = None;
    // The number of blocks, whose text is kept.
    let mut depth = 0usize;
    for (event, range) in Parser::new_ext(markdown, Options::ENABLE_TABLES).into_offset_iter() {
        if inline(&event) {
            if depth == 0 {
                let start = text.take().map_or(range.start, |text| text.start);
                text = Some(start..range.end);
            }
            continue;
        }
        texts.extend(text.take());
        match &event {
            Event::Start(tag) if kept(&tag.to_end()) => depth += 1,
            Event::End(tag) if kept(tag) => depth -= 1,
            _ => {}
        }
    }
    texts.extend(text);
    texts
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The Markdown formatted in a width.
    fn format_md(md: &str, max_width: usize) -> String {
        MarkdownFormatter {
            max_width,
            ..Default::default()
        }
        .format_md(md)
        .expect("formatted Markdown")
    }

    #[test]
    fn code_blocks() {
        assert_eq!(
            format_md("# Code\n\n```mu,circle\nx=1;\n```\n\nText.\n", 100),
            "# Code\n\n```mu,circle\nx = 1;\n```\n\nText.\n"
        );
    }

    #[test]
    fn kept_code_blocks() {
        let md = "```mu?no_format\nx=1;\n```\n\n```mu\nx = = 1;\n```\n\n```rust\nlet x=1;\n```\n\n```mu\nx=1;\n";
        assert_eq!(format_md(md, 100), md);
    }

    #[test]
    fn code_blocks_in_containers() {
        assert_eq!(
            format_md(
                "- Item\n\n  ```mu\n  x=1;\n\n  y=2;\n  ```\n\n> ```mu\n> z=3;\n> ```\n",
                100
            ),
            "- Item\n\n  ```mu\n  x = 1;\n\n  y = 2;\n  ```\n\n> ```mu\n> z = 3;\n> ```\n"
        );
    }

    #[test]
    fn code_blocks_in_width() {
        assert_eq!(
            format_md("```mu\nx = f(first_argument, second_argument);\n```\n", 30),
            "```mu\nx = f(\n    first_argument,\n    second_argument,\n);\n```\n"
        );
    }

    #[test]
    fn wrapped_texts() {
        assert_eq!(
            format_md(
                "A short line.\n\n- An item, which is too long for one line.  \n  Its next line.\n",
                24
            ),
            "A short line.\n\n- An item, which is too\n  long for one line.  \n  Its next line.\n"
        );
    }

    #[test]
    fn unbroken_links_and_code() {
        assert_eq!(
            format_md(
                "See the [Range\nLists](range.md) and `a  b` of a long line.\n",
                20
            ),
            "See the\n[Range Lists](range.md)\nand `a b` of a long\nline.\n"
        );
    }

    #[test]
    fn kept_blocks() {
        let md = "# A heading, which is too long\n\n| A table | which is too long |\n|---|---|\n\n> A quote, which is too long\n";
        assert_eq!(format_md(md, 10), md);
    }
}
