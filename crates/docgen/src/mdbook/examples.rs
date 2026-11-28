// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! Generate an mdBook of the µcad examples of a folder, e.g. `examples`.

use std::{
    error::Error,
    path::{Path, PathBuf},
};

use mucad_lang_base::MUCAD_EXTENSIONS;
use mucad_lang_markdown::{Markdown, MdBook, MdBookConfig, MdBookSummary, MdBookSummaryEntry};

use crate::GenerateDoc;

/// The README of a folder of examples, which is its chapter.
const README: &str = "README.md";

/// Documentation generator for a folder of examples as mdBook: the `README.md` of the folder is
/// the first chapter, each µcad file a page with its code and model, and each sub-folder with a
/// `README.md` a chapter with its examples.
///
/// A Markdown file next to a µcad file with the same name, e.g. `brick.md` for `brick.mu`,
/// describes the example above its code.
pub struct ExamplesDocGenerator {
    pub path: PathBuf,
}

impl ExamplesDocGenerator {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    /// Add the chapter of the folder `dir`, at `rel` in the book, at the `level` of the summary.
    fn add_folder(
        dir: &Path,
        rel: &Path,
        level: usize,
        mdbook: &mut MdBook,
        entries: &mut Vec<MdBookSummaryEntry>,
    ) -> Result<(), Box<dyn Error>> {
        let readme = read(&dir.join(README))?;
        let name = dir.file_name().unwrap_or_default().to_string_lossy();
        entries.push(MdBookSummaryEntry::new(
            level,
            title(&readme).unwrap_or(&name),
            rel.join(README),
        ));
        mdbook.add_md(rel.join(README), parse(&readme, dir)?);

        let mut paths = std::fs::read_dir(dir)?
            .map(|entry| entry.map(|entry| entry.path()))
            .collect::<Result<Vec<_>, _>>()?;
        paths.sort();
        let (folders, files): (Vec<_>, Vec<_>) = paths.into_iter().partition(|path| path.is_dir());

        for file in files.iter().filter(|file| is_mucad(file)) {
            let stem = file.file_stem().unwrap_or_default().to_string_lossy();
            let description = match file.with_extension("md") {
                md if md.is_file() => read(&md)?,
                _ => format!("# {stem}\n"),
            };
            // The name of the code block, an identifier.
            let block_name: String = stem
                .chars()
                .map(|c| if c.is_alphanumeric() { c } else { '_' })
                .collect();
            let page = format!(
                "{}\n\n```mu,{block_name}\n{}\n```\n",
                description.trim_end(),
                read(file)?.trim_end()
            );
            let path = rel.join(format!("{stem}.md"));
            entries.push(MdBookSummaryEntry::new(
                level + 1,
                title(&description).unwrap_or(&stem),
                &path,
            ));
            mdbook.add_md(path, parse(&page, file)?);
        }

        for folder in folders
            .iter()
            .filter(|folder| folder.join(README).is_file())
        {
            let name = folder.file_name().unwrap_or_default();
            Self::add_folder(folder, &rel.join(name), level + 1, mdbook, entries)?;
        }
        Ok(())
    }
}

impl GenerateDoc<MdBook> for ExamplesDocGenerator {
    fn generate_doc(&self) -> Result<MdBook, Box<dyn Error>> {
        let mut mdbook = MdBook::new(MdBookConfig::default());
        let mut entries = Vec::new();
        Self::add_folder(&self.path, Path::new(""), 0, &mut mdbook, &mut entries)?;
        if let Some(title) = title(&read(&self.path.join(README))?) {
            mdbook.config.set_title(title);
        }
        mdbook.add_md("SUMMARY.md", MdBookSummary::from_iter(entries));
        Ok(mdbook)
    }
}

/// Whether `path` is a µcad file, e.g. `brick.mu`.
fn is_mucad(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| MUCAD_EXTENSIONS.contains(&extension))
}

/// The text of the file `path`.
fn read(path: &Path) -> Result<String, Box<dyn Error>> {
    std::fs::read_to_string(path).map_err(|err| format!("{}: {err}", path.display()).into())
}

/// The Markdown `text` of the file `path`.
fn parse(text: &str, path: &Path) -> Result<Markdown, Box<dyn Error>> {
    text.parse()
        .map_err(|err| format!("{}: {err}", path.display()).into())
}

/// The text of the first heading `# …` of the Markdown `text`, e.g. `µcad Examples`.
fn title(text: &str) -> Option<&str> {
    text.lines()
        .find_map(|line| line.strip_prefix("# "))
        .map(str::trim)
}
