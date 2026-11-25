// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Format the mdBooks, the Markdown files and the examples of the repository.

use std::{collections::BTreeSet, error::Error, path::PathBuf, process::Command};

use mucad_driver::prelude as mu;

/// Format the µcad and Markdown files of the mdBooks in `docs`, the Markdown files of git, e.g.
/// the READMEs, and the µcad files of `examples`. Test data and licenses are not formatted.
///
/// With `check`, the files are only checked, which fails, if a file is not formatted.
pub fn format(check: bool) -> Result<(), Box<dyn Error>> {
    let mut files = BTreeSet::new();
    for book in glob::glob("docs/*/book.toml")? {
        let book = book?;
        let dir = book.parent().unwrap_or(&book);
        files.extend(mu::Formatter::files(dir).map_err(|err| format!("{err:?}"))?);
    }
    files.extend(markdown_files()?);
    files.extend(mu::Formatter::files("examples").map_err(|err| format!("{err:?}"))?);

    let formatter = mu::Formatter::new();
    let (mut changed, mut failed) = (0, 0);
    for file in &files {
        match formatter.format_file(file, check) {
            Ok(true) => {
                changed += 1;
                let state = if check { "Not formatted" } else { "Formatted" };
                println!("{state}: {}", file.display());
            }
            Ok(false) => {}
            Err(err) => {
                failed += 1;
                eprintln!("{}: {err:?}", file.display());
            }
        }
    }
    let state = if check { "not formatted" } else { "formatted" };
    println!(
        "{changed} of {} files {state}, {failed} with errors.",
        files.len()
    );
    match failed > 0 || (check && changed > 0) {
        true => Err("Not all files are formatted.".into()),
        false => Ok(()),
    }
}

/// The Markdown files of git, also the new ones, which are not ignored, without test data and
/// licenses.
fn markdown_files() -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let output = Command::new("git")
        .args([
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "*.md",
        ])
        .output()?;
    if !output.status.success() {
        return Err(String::from_utf8_lossy(&output.stderr).into());
    }
    Ok(String::from_utf8(output.stdout)?
        .lines()
        .map(PathBuf::from)
        .filter(|path| {
            !path.components().any(|part| part.as_os_str() == "tests")
                && !path
                    .file_name()
                    .is_some_and(|name| name.to_string_lossy().starts_with("LICENSE"))
                && path.exists()
        })
        .collect())
}
