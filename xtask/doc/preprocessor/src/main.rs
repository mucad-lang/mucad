// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! mdBook preprocessor for the µcad books.
//!
//! mdBook calls `mdbook-mucad supports <renderer>` to check the renderer, and then
//! `mdbook-mucad` with the book as JSON on stdin, which writes the processed book to stdout.

use mdbook_mucad::Mucad;
use mdbook_preprocessor::{Preprocessor, errors::Result};

fn main() {
    let mut args = std::env::args().skip(1);
    let result = match (args.next().as_deref(), args.next()) {
        (Some("supports"), Some(renderer)) => supports(&renderer),
        (None, _) => preprocess(),
        (Some(arg), _) => {
            eprintln!("unknown argument: {arg}");
            std::process::exit(1);
        }
    };

    if let Err(err) = result {
        eprintln!("{err}");
        std::process::exit(1);
    }
}

/// Exit with 0, if the renderer is supported, or with 1 otherwise.
fn supports(renderer: &str) -> Result<()> {
    if !Mucad::default().supports_renderer(renderer)? {
        std::process::exit(1);
    }
    Ok(())
}

/// Process the book from stdin and write it to stdout.
fn preprocess() -> Result<()> {
    let (ctx, book) = mdbook_preprocessor::parse_input(std::io::stdin())?;
    let book = Mucad::default().run(&ctx, book)?;
    serde_json::to_writer(std::io::stdout(), &book)?;
    Ok(())
}
