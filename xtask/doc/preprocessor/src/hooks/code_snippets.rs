// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hook, which replaces µcad code blocks by code snippets.

use std::ops::Range;

use mdbook_preprocessor::errors::Result;
use mucad_lang_markdown::{
    CodeBlockHeader,
    pulldown_cmark::{CodeBlockKind, Event, Parser, Tag, TagEnd},
};

use super::Hook;

/// Replace µcad code blocks, e.g. ```` ```mu,circle ````, by
/// `<mucad-codesnippet>{code}</mucad-codesnippet>`, which shows the code with its model.
///
/// The rest of the Markdown stays as it is.
pub struct CodeSnippets;

impl Hook for CodeSnippets {
    fn run(&self, content: &str, _page: &std::path::Path) -> Result<String> {
        let mut markdown = String::with_capacity(content.len());
        // The end of the Markdown, which has been copied.
        let mut copied = 0;
        // The range and the code of the current µcad code block.
        let mut block: Option<(Range<usize>, String)> = None;

        for (event, range) in Parser::new(content).into_offset_iter() {
            match event {
                Event::Start(Tag::CodeBlock(CodeBlockKind::Fenced(info)))
                    if CodeBlockHeader::is_mucad(&info) =>
                {
                    block = Some((range, String::new()));
                }
                Event::Text(text) => {
                    if let Some((_, code)) = &mut block {
                        code.push_str(&text);
                    }
                }
                Event::End(TagEnd::CodeBlock) => {
                    if let Some((range, code)) = block.take() {
                        markdown.push_str(&content[copied..range.start]);
                        markdown.push_str(&Self::code_snippet(content, &range, &code));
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

impl CodeSnippets {
    /// The code snippet of the code block at `range` in `content`, as an HTML block, whose content
    /// Markdown keeps as it is.
    ///
    /// The start tag is in its own line, which starts the HTML block, and the code is in the next
    /// line with escaped line breaks, because an empty line ends the HTML block.
    fn code_snippet(content: &str, range: &Range<usize>, code: &str) -> String {
        let line_start = content[..range.start].rfind('\n').map_or(0, |i| i + 1);
        // The line prefix of the code block, e.g. `> ` in a block quote or `- ` in a list.
        let prefix = &content[line_start..range.start];
        // The prefix of the next lines, e.g. `> ` in a block quote or `  ` in a list.
        let indent: String = prefix
            .chars()
            .map(|c| if c == '>' { '>' } else { ' ' })
            .collect();

        let mut snippet = String::new();
        // An HTML block cannot interrupt a paragraph, unlike a code block.
        if Self::follows_text(&content[..line_start])
            && prefix.chars().all(|c| c == '>' || c == ' ')
        {
            snippet.push_str(&format!("\n{indent}"));
        }
        snippet.push_str("<mucad-codesnippet>\n");
        snippet.push_str(&indent);
        snippet.push_str(&Self::escape(code.trim_end_matches('\n')));
        snippet.push_str("</mucad-codesnippet>");
        if content[..range.end].ends_with('\n') {
            snippet.push('\n');
        }
        snippet
    }

    /// Whether the last line of `markdown` is not empty, e.g. the text of a paragraph.
    fn follows_text(markdown: &str) -> bool {
        markdown
            .strip_suffix('\n')
            .and_then(|markdown| markdown.lines().next_back())
            .is_some_and(|line| !line.trim_start_matches(['>', ' ']).is_empty())
    }

    /// The code as text of HTML in one line.
    fn escape(code: &str) -> String {
        code.replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;")
            .replace('\n', "&#10;")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The HTML of the Markdown after the hook.
    fn html(markdown: &str) -> String {
        let markdown = CodeSnippets
            .run(markdown, std::path::Path::new("README.md"))
            .expect("Markdown");
        let mut html = String::new();
        mucad_lang_markdown::pulldown_cmark::html::push_html(&mut html, Parser::new(&markdown));
        html
    }

    #[test]
    fn code_block() {
        assert_eq!(
            html("# Circle\n\n```mu,circle\nstd::geo2d::Circle(r = 10mm);\n```\n\nText\n"),
            "<h1>Circle</h1>\n\
             <mucad-codesnippet>\n\
             std::geo2d::Circle(r = 10mm);</mucad-codesnippet>\n\
             <p>Text</p>\n"
        );
    }

    #[test]
    fn empty_lines_and_markdown_in_code() {
        assert_eq!(
            html("```mu\n// *a* & <b>\n\nx = [1, 2] * 3;\n```\n"),
            "<mucad-codesnippet>\n\
             // *a* &amp; &lt;b&gt;&#10;&#10;x = [1, 2] * 3;</mucad-codesnippet>\n"
        );
    }

    #[test]
    fn other_code_blocks() {
        let markdown = "```sh\nmucad check\n```\n\n```\ncode\n```\n\n    indented\n";
        assert_eq!(
            CodeSnippets
                .run(markdown, std::path::Path::new("README.md"))
                .expect("Markdown"),
            markdown
        );
    }

    #[test]
    fn list_item() {
        assert_eq!(
            html("- Item\n\n  ```mu\n  x = 1;\n\n  y = 2;\n  ```\n"),
            "<ul>\n<li>\n<p>Item</p>\n<mucad-codesnippet>\n\
             x = 1;&#10;&#10;y = 2;</mucad-codesnippet>\n</li>\n</ul>\n"
        );
    }

    #[test]
    fn block_quote() {
        assert_eq!(
            html("> ```mu\n> x = 1;\n> ```\n"),
            "<blockquote>\n<mucad-codesnippet>\nx = 1;</mucad-codesnippet>\n</blockquote>\n"
        );
    }

    #[test]
    fn after_paragraph() {
        assert_eq!(
            html("Text\n```mu\nx = 1;\n```\n"),
            "<p>Text</p>\n<mucad-codesnippet>\nx = 1;</mucad-codesnippet>\n"
        );
    }
}
