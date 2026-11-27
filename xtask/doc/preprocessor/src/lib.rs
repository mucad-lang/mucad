// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! mdBook preprocessor for the µcad books.

mod hooks;

pub use hooks::*;

use mdbook_preprocessor::{Preprocessor, PreprocessorContext, book::Book, errors::Result};

/// The µcad preprocessor, registered as `[preprocessor.mucad]` in `book.toml`, which runs its
/// hooks on each chapter.
pub struct Mucad {
    hooks: Vec<Box<dyn Hook>>,
}

impl Default for Mucad {
    /// The preprocessor with all hooks.
    fn default() -> Self {
        Self {
            // The markers first, whose Markdown may contain code blocks.
            hooks: vec![
                Box::new(Markers(language_hooks().into())),
                Box::new(CodeSnippets),
            ],
        }
    }
}

impl Preprocessor for Mucad {
    fn name(&self) -> &str {
        "mucad"
    }

    fn run(&self, _ctx: &PreprocessorContext, mut book: Book) -> Result<Book> {
        let mut result = Ok(());
        book.for_each_chapter_mut(|chapter| {
            if result.is_err() {
                return;
            }
            result = self.hooks.iter().try_for_each(|hook| {
                chapter.content = hook.run(&chapter.content)?;
                Ok(())
            });
        });
        result.map(|_| book)
    }

    fn supports_renderer(&self, renderer: &str) -> Result<bool> {
        Ok(renderer == "html")
    }
}
