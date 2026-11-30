// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! mdBook preprocessor for the µcad books.

mod hooks;

pub use hooks::*;

use mdbook_preprocessor::{
    Preprocessor, PreprocessorContext,
    book::Book,
    errors::{Error, Result},
};

/// The µcad version of the preprocessor, the version of the workspace.
pub const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Check that a book has the µcad `version` of the preprocessor, `version` of
/// `[preprocessor.mucad]` in `book.toml`, which `cargo xtask change-version` sets.
fn check_version(version: Option<String>) -> Result<()> {
    match version {
        Some(version) if version == VERSION => Ok(()),
        Some(version) => Err(Error::msg(format!(
            "The book is for µcad {version}, not for µcad {VERSION}"
        ))),
        None => Err(Error::msg(format!(
            "The book needs the µcad version: `version = \"{VERSION}\"` in [preprocessor.mucad]"
        ))),
    }
}

/// The µcad preprocessor, registered as `[preprocessor.mucad]` in `book.toml`, which runs its
/// hooks on each chapter.
pub struct Mucad {
    hooks: Vec<Box<dyn Hook>>,
}

impl Default for Mucad {
    /// The preprocessor with all hooks.
    fn default() -> Self {
        Self {
            // The markers first, whose Markdown may contain code blocks and library symbols.
            hooks: vec![
                Box::new(Todos),
                Box::new(Markers(language_hooks().into())),
                Box::new(Links::default()),
                Box::new(CodeSnippets),
            ],
        }
    }
}

impl Preprocessor for Mucad {
    fn name(&self) -> &str {
        "mucad"
    }

    fn run(&self, ctx: &PreprocessorContext, mut book: Book) -> Result<Book> {
        check_version(ctx.config.get("preprocessor.mucad.version")?)?;
        let mut result = Ok(());
        book.for_each_chapter_mut(|chapter| {
            if result.is_err() {
                return;
            }
            // A draft chapter has no path, nor content.
            let page = chapter.path.clone().unwrap_or_default();
            result = self.hooks.iter().try_for_each(|hook| {
                chapter.content = hook.run(&chapter.content, &page)?;
                Ok(())
            });
        });
        result.map(|_| book)
    }

    fn supports_renderer(&self, renderer: &str) -> Result<bool> {
        Ok(renderer == "html")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A book needs the version of the preprocessor.
    #[test]
    fn version() {
        assert!(check_version(Some(VERSION.into())).is_ok());
        assert!(check_version(Some("0.0.1".into())).is_err());
        assert!(check_version(None).is_err());
    }
}
