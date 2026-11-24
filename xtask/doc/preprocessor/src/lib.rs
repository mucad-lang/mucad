// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! mdBook preprocessor for the µcad books.

use mdbook_preprocessor::{Preprocessor, PreprocessorContext, book::Book, errors::Result};

/// The µcad preprocessor, registered as `[preprocessor.mucad]` in `book.toml`.
pub struct Mucad;

impl Preprocessor for Mucad {
    fn name(&self) -> &str {
        "mucad"
    }

    fn run(&self, _ctx: &PreprocessorContext, book: Book) -> Result<Book> {
        Ok(book)
    }

    fn supports_renderer(&self, renderer: &str) -> Result<bool> {
        Ok(renderer == "html")
    }
}
