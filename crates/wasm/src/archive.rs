// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! ZIP files of the exports of a model.

use std::io::Write;
use std::path::{Component, Path};

use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

/// A ZIP file with the `files`, each with its name and content.
///
/// Fails for files with the same name.
pub fn zip(
    files: impl IntoIterator<Item = (std::path::PathBuf, Vec<u8>)>,
) -> Result<Vec<u8>, String> {
    /// The name of a file in a ZIP file, e.g. `base.stl` for `base.stl`, `../base.stl` or
    /// `/base.stl`: the path without its root and parent directories, with `/` between its parts.
    fn entry_name(path: &Path) -> String {
        path.components()
            .filter_map(|component| match component {
                Component::Normal(part) => Some(part.to_string_lossy()),
                _ => None,
            })
            .collect::<Vec<_>>()
            .join("/")
    }

    let mut zip = ZipWriter::new(std::io::Cursor::new(Vec::new()));
    let options = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    for (path, content) in files {
        zip.start_file(entry_name(&path), options)
            .map_err(|err| err.to_string())?;
        zip.write_all(&content).map_err(|err| err.to_string())?;
    }
    Ok(zip.finish().map_err(|err| err.to_string())?.into_inner())
}
