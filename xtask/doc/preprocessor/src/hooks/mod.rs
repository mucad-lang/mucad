// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The hooks of the preprocessor, which change the Markdown of the chapters.

mod code_snippets;
mod language;
mod markers;

pub use code_snippets::CodeSnippets;
pub use language::{builtin_markdown, language_hooks};
pub use markers::{Markers, NamedHook};

use mdbook_preprocessor::errors::Result;

/// A hook of the preprocessor, which changes the Markdown of a chapter.
pub trait Hook {
    /// The Markdown of a chapter after the hook, e.g. with replaced code blocks.
    fn run(&self, content: &str) -> Result<String>;
}
