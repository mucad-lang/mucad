// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hooks of the preprocessor, which change the Markdown of the chapters.

mod code_snippets;
mod language;
mod links;
mod markers;
mod todos;

pub use code_snippets::CodeSnippets;
pub use language::{builtin_markdown, language_hooks};
pub use links::Links;
pub use markers::{Markers, NamedHook};
pub use todos::Todos;

use mdbook_preprocessor::errors::Result;

/// A hook of the preprocessor, which changes the Markdown of a chapter.
pub trait Hook {
    /// The Markdown of a chapter after the hook, e.g. with replaced code blocks, at the path
    /// `page` in the source folder of the book, e.g. `grammar/statements.md`.
    fn run(&self, content: &str, page: &std::path::Path) -> Result<String>;
}
