// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The recent files of the desktop app, which are stored in its config folder, the most recent
//! one first, e.g. to open it, when the app starts.
//!
//! Each window of the app is a process, which changes the stored recent files of the others.

use std::{
    path::{Path, PathBuf},
    sync::Mutex,
};

/// The maximum number of recent files.
const MAX_RECENT_FILES: usize = 10;

/// The name of the file of the recent files in the config folder, one path per line.
const STORE: &str = "recent_files.txt";

/// The recent files, the most recent one first, and their store.
pub struct RecentFiles {
    /// The file, in which the recent files are stored, `None` without a config folder.
    store: Option<PathBuf>,
    /// The paths of the recent files, the most recent one first.
    files: Mutex<Vec<PathBuf>>,
}

impl RecentFiles {
    /// Load the recent files of the config folder `dir`, none without a config folder or a store.
    pub fn load(dir: Option<PathBuf>) -> Self {
        let store = dir.map(|dir| dir.join(STORE));
        let files = store.as_deref().map(read).unwrap_or_default();
        Self {
            store,
            files: Mutex::new(files),
        }
    }

    /// The paths of the recent files, the most recent one first.
    pub fn files(&self) -> Vec<PathBuf> {
        self.files
            .lock()
            .map(|files| files.clone())
            .unwrap_or_default()
    }

    /// Make `path` the most recent file, e.g. after opening or saving it.
    pub fn add(&self, path: &Path) {
        // An absolute path stays the same file, if the working directory changes.
        let path = std::path::absolute(path).unwrap_or_else(|_| path.to_path_buf());
        self.update(|files| {
            files.retain(|file| *file != path);
            files.insert(0, path);
            files.truncate(MAX_RECENT_FILES);
        });
    }

    /// Forget `path`, e.g. after it cannot be read anymore.
    pub fn remove(&self, path: &Path) {
        self.update(|files| files.retain(|file| file != path));
    }

    /// Change the recent files with `change` and store them.
    ///
    /// The stored recent files are read before, which another process, e.g. another window,
    /// may have changed. The recent files are a convenience, so an error of the store is ignored.
    fn update(&self, change: impl FnOnce(&mut Vec<PathBuf>)) {
        let Ok(mut files) = self.files.lock() else {
            return;
        };
        let Some(store) = &self.store else {
            return change(&mut files);
        };
        *files = read(store);
        change(&mut files);
        // Paths, which are no Unicode, cannot be stored in lines of text.
        let text: String = files
            .iter()
            .filter_map(|file| file.to_str())
            .map(|file| format!("{file}\n"))
            .collect();
        if let Some(dir) = store.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(store, text);
    }
}

/// Read the stored recent files, none without a store.
fn read(store: &Path) -> Vec<PathBuf> {
    std::fs::read_to_string(store)
        .map(|text| {
            text.lines()
                .filter(|line| !line.is_empty())
                .map(PathBuf::from)
                .take(MAX_RECENT_FILES)
                .collect()
        })
        .unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new empty config folder for a test.
    fn config_dir(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("mucad-desktop-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        dir
    }

    /// The most recent file is first, a file is listed once, and the files are stored.
    #[test]
    fn recent_files() {
        let dir = config_dir("recent");
        let recent = RecentFiles::load(Some(dir.clone()));
        assert!(recent.files().is_empty());

        recent.add(Path::new("/a.mu"));
        recent.add(Path::new("/b.mu"));
        recent.add(Path::new("/a.mu"));
        assert_eq!(
            recent.files(),
            [PathBuf::from("/a.mu"), PathBuf::from("/b.mu")]
        );
        assert_eq!(RecentFiles::load(Some(dir.clone())).files(), recent.files());

        recent.remove(Path::new("/a.mu"));
        assert_eq!(
            RecentFiles::load(Some(dir.clone())).files(),
            [PathBuf::from("/b.mu")]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Only the most recent files are kept.
    #[test]
    fn maximum() {
        let dir = config_dir("maximum");
        let recent = RecentFiles::load(Some(dir.clone()));
        for i in 0..=MAX_RECENT_FILES {
            recent.add(&PathBuf::from(format!("/{i}.mu")));
        }
        let files = recent.files();
        assert_eq!(files.len(), MAX_RECENT_FILES);
        assert_eq!(files[0], PathBuf::from(format!("/{MAX_RECENT_FILES}.mu")));
        let _ = std::fs::remove_dir_all(dir);
    }

    /// The recent files, which another process stored, are kept.
    #[test]
    fn other_process() {
        let dir = config_dir("other");
        let (recent, other) = (
            RecentFiles::load(Some(dir.clone())),
            RecentFiles::load(Some(dir.clone())),
        );
        recent.add(Path::new("/a.mu"));
        other.add(Path::new("/b.mu"));
        assert_eq!(
            RecentFiles::load(Some(dir.clone())).files(),
            [PathBuf::from("/b.mu"), PathBuf::from("/a.mu")]
        );
        let _ = std::fs::remove_dir_all(dir);
    }

    /// Without a config folder, the recent files are not stored.
    #[test]
    fn without_store() {
        let recent = RecentFiles::load(None);
        recent.add(Path::new("/a.mu"));
        assert_eq!(recent.files(), [PathBuf::from("/a.mu")]);
    }
}
