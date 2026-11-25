// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! µcad code formatter

use std::path::{Path, PathBuf};

use miette::IntoDiagnostic;

use crate::prelude as mu;

/// The folders, which are not searched for files to format: builds, e.g. `book` of an mdBook
/// with copies of its µcad files, and dependencies.
const SKIPPED_DIRS: [&str; 3] = ["target", "node_modules", "book"];

/// Formats µcad code and Markdown, e.g. of a documentation, with its µcad code blocks.
#[derive(Debug, Default)]
pub struct Formatter {
    config: mu::FormatConfig,
}

impl Formatter {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn with_config(mut self, config: mu::FormatConfig) -> Self {
        self.config = config;
        self
    }
}

impl Formatter {
    /// Formats a `Source` and return a formatted source and a flag if formatting has happened.
    pub fn format(&self, source: impl Into<mu::Source>) -> Result<mu::Formatted, mu::FormatError> {
        mu::format(source, &self.config)
    }

    /// Format Markdown, e.g. of a documentation, see [`mu::format::MarkdownFormatter`].
    pub fn format_markdown(&self, md: &str) -> Result<String, mu::FormatError> {
        mu::format::MarkdownFormatter::from(&self.config).format_md(md)
    }

    /// Format a µcad file or a Markdown file, by its extension `.md`, and return whether it
    /// changed. With `check`, the file is not written.
    pub fn format_file(&self, path: impl AsRef<Path>, check: bool) -> miette::Result<bool> {
        let path = path.as_ref();
        let source = mu::Source::load(path).into_diagnostic()?;
        let formatted = match is_markdown(path) {
            true => self.format_markdown(source.code()),
            false => self
                .format(source.clone())
                .map(|formatted| formatted.source.code().to_string()),
        }
        .map_err(|err| Self::report(err, &source))?;
        let changed = formatted != source.code();
        if changed && !check {
            std::fs::write(path, formatted).into_diagnostic()?;
        }
        Ok(changed)
    }

    /// The report of an error of formatting `source`, with its diagnostics.
    pub fn report(error: mu::FormatError, source: &mu::Source) -> miette::Report {
        match error {
            mu::FormatError::Parse(issues) => {
                match issues
                    .into_diagnostics()
                    .render_to_string(source, &Default::default())
                {
                    Ok(report) => miette::miette!("Parse error:\n{report}"),
                    Err(err) => miette::miette!("Parse error: {err}"),
                }
            }
            mu::FormatError::InvalidFormat { formatted, issues } => {
                let report = issues
                    .into_diagnostics()
                    .render_to_string(formatted.as_ref(), &Default::default())
                    .unwrap_or_default();
                miette::miette!(
                    "The formatted code cannot be parsed, the document is unchanged. This is an \
                     error of the formatter, please report it with the document:\n{report}"
                )
            }
        }
    }

    /// The µcad and Markdown files of `path`, sorted: the file itself, the files of the source
    /// folder of an mdBook, e.g. `docs/reference`, or the files of a folder and its subfolders,
    /// without builds and dependencies, e.g. `target`.
    pub fn files(path: impl AsRef<Path>) -> miette::Result<Vec<PathBuf>> {
        let path = path.as_ref();
        if !path.is_dir() {
            return Ok(vec![path.to_path_buf()]);
        }
        let book = path.join("book.toml");
        let dir = match book.exists() {
            true => path.join(
                mu::md::MdBookConfig::load(&book)
                    .into_diagnostic()?
                    .src_path(),
            ),
            false => path.to_path_buf(),
        };
        let mut files = Vec::new();
        collect_files(&dir, &mut files).into_diagnostic()?;
        files.sort();
        Ok(files)
    }
}

/// Whether `path` is a Markdown file, e.g. `README.md`.
fn is_markdown(path: &Path) -> bool {
    path.extension().is_some_and(|extension| extension == "md")
}

/// Whether `path` is a µcad file, e.g. `brick.mu`.
fn is_mucad(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| mu::MUCAD_EXTENSIONS.contains(&extension))
}

/// Add the µcad and Markdown files of `dir` and its subfolders to `files`.
fn collect_files(dir: &Path, files: &mut Vec<PathBuf>) -> std::io::Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let path = entry?.path();
        let name = path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if path.is_dir() {
            if !name.starts_with('.') && !SKIPPED_DIRS.contains(&name) {
                collect_files(&path, files)?;
            }
        } else if is_mucad(&path) || is_markdown(&path) {
            files.push(path);
        }
    }
    Ok(())
}
