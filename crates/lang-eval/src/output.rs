// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The output of an evaluation, e.g. of `print`.

use std::sync::Arc;

/// Where the lines go, which an evaluation prints, e.g. with `print`: to stdout by default, or
/// e.g. into a log file or the console of an editor.
#[derive(Clone)]
pub struct Output(Arc<dyn Fn(&str) + Send + Sync>);

impl Output {
    /// An output, which writes each line with `write`.
    pub fn new(write: impl Fn(&str) + Send + Sync + 'static) -> Self {
        Self(Arc::new(write))
    }

    /// Write a line.
    pub fn write(&self, line: &str) {
        (self.0)(line)
    }
}

impl Default for Output {
    /// The output to stdout.
    fn default() -> Self {
        Self::new(|line| println!("{line}"))
    }
}

impl std::fmt::Debug for Output {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Output")
    }
}
