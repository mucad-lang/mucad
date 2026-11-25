// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

use std::path::Path;

use miette::IntoDiagnostic;

use crate::{Cli, commands::RunCommand};

/// Format a µcad file, a Markdown file with its µcad code blocks, or the files of a folder, e.g.
/// of an mdBook.
#[derive(clap::Parser)]
pub struct Format {
    /// Input µcad or Markdown file (`.md`), or a folder, e.g. of an mdBook, whose µcad and
    /// Markdown files are formatted. If not set, we read from stdin and write to stdout.
    pub input: Option<String>,
    /// Only check that the files are formatted, without writing them. Fails, if a file is not
    /// formatted.
    #[arg(long)]
    pub check: bool,
    /// Read Markdown instead of µcad code from stdin.
    #[arg(long)]
    pub markdown: bool,
}

impl RunCommand<()> for Format {
    fn run(&self, cli: &Cli) -> miette::Result<()> {
        use mucad_driver::prelude as mu;
        let formatter = mu::Formatter::new().with_config((&cli.config.format).into());

        let Some(input) = &self.input else {
            return self.format_stdin(&formatter);
        };
        let path = Path::new(input);
        if path.is_dir() {
            return self.format_files(&formatter, path);
        }
        match (formatter.format_file(path, self.check)?, self.check) {
            (true, true) => Err(miette::miette!("Document is not formatted.")),
            (true, false) => {
                eprintln!("Formatted document.");
                Ok(())
            }
            (false, _) => {
                eprintln!("Document has been already formatted.");
                Ok(())
            }
        }
    }
}

impl Format {
    /// Format µcad code or Markdown from stdin to stdout.
    fn format_stdin(&self, formatter: &mucad_driver::Formatter) -> miette::Result<()> {
        use mucad_driver::prelude as mu;
        let source = mu::Source::stdin().into_diagnostic()?;
        let formatted = match self.markdown {
            true => formatter.format_markdown(source.code()),
            false => formatter
                .format(source.clone())
                .map(|formatted| formatted.source.code().to_string()),
        }
        .map_err(|err| mu::Formatter::report(err, &source))?;
        if self.check {
            return match formatted == source.code() {
                true => Ok(()),
                false => Err(miette::miette!("Document is not formatted.")),
            };
        }
        print!("{formatted}");
        Ok(())
    }

    /// Format the µcad and Markdown files of a folder, e.g. of an mdBook. A file with errors
    /// is reported and unchanged, the other files are formatted.
    fn format_files(&self, formatter: &mucad_driver::Formatter, dir: &Path) -> miette::Result<()> {
        let files = mucad_driver::Formatter::files(dir)?;
        let (mut changed, mut failed) = (0, 0);
        for file in &files {
            match formatter.format_file(file, self.check) {
                Ok(true) => {
                    changed += 1;
                    let state = if self.check {
                        "Not formatted"
                    } else {
                        "Formatted"
                    };
                    eprintln!("{state}: {}", file.display());
                }
                Ok(false) => {}
                Err(err) => {
                    failed += 1;
                    eprintln!("{}: {err:?}", file.display());
                }
            }
        }
        let state = if self.check {
            "not formatted"
        } else {
            "formatted"
        };
        eprintln!(
            "{changed} of {} files {state}, {failed} with errors.",
            files.len()
        );
        match failed > 0 || (self.check && changed > 0) {
            true => Err(miette::miette!("Not all files are formatted.")),
            false => Ok(()),
        }
    }
}
