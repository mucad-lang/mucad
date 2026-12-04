// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! µcad desktop app: a µcad file in the editor and the viewer of the web components in a native
//! window, see `editors/web-components`, with native dialogs and files.
//!
//! Each window is a process of its own, File → New Window starts another one with a new file.

// No additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod menu;
mod recent;

use mucad_lang_base::{MUCAD_EXTENSIONS, Source};
use percent_encoding::percent_decode_str;
use recent::RecentFiles;
use std::path::{Path, PathBuf};
use tauri::{
    Manager, State,
    ipc::{InvokeBody, Request},
};
use tauri_plugin_dialog::{DialogExt, FilePath};

/// The argument of the process of a new window, which starts with a new file instead of the
/// most recent file.
const NEW_WINDOW: &str = "--new-window";

/// Whether the window starts with a new file, see [`NEW_WINDOW`].
struct NewFile(bool);

/// Start a new process of the app with a new window, which runs on after this one ends.
fn new_window() -> std::io::Result<()> {
    let mut child = std::process::Command::new(std::env::current_exe()?)
        .arg(NEW_WINDOW)
        .spawn()?;
    // Waiting for the end of the process frees it, on Unix it stays a zombie until then.
    std::thread::spawn(move || child.wait());
    Ok(())
}

/// The path of a file of a dialog.
fn path(path: FilePath) -> Result<PathBuf, String> {
    path.into_path().map_err(|error| error.to_string())
}

/// Read the µcad file `path`, which fails for other files, e.g. a dropped image.
fn load(path: &Path) -> Result<Source, String> {
    let extension = path.extension().and_then(|extension| extension.to_str());
    if !extension.is_some_and(|extension| MUCAD_EXTENSIONS.contains(&extension)) {
        return Err(format!("{} is no µcad file", path.display()));
    }
    Source::load(path).map_err(|error| format!("{}: {error}", path.display()))
}

/// Read the µcad file `path`, which fails for other files, e.g. a dropped image, and make it the
/// most recent file.
#[tauri::command]
fn read_file(recent: State<RecentFiles>, path: PathBuf) -> Result<Source, String> {
    let source = load(&path)?;
    recent.add(&path);
    Ok(source)
}

/// Read the most recent file, which can be read, `None` if there is none or a new window starts
/// with a new file.
///
/// The recent files, which cannot be read anymore, e.g. deleted ones, are forgotten.
#[tauri::command]
fn read_recent_file(recent: State<RecentFiles>, new_file: State<NewFile>) -> Option<Source> {
    if new_file.0 {
        return None;
    }
    recent
        .files()
        .into_iter()
        .find_map(|path| load(&path).inspect_err(|_| recent.remove(&path)).ok())
}

/// Write the µcad `code` into the file `path` and make it the most recent file.
#[tauri::command]
fn write_file(recent: State<RecentFiles>, path: PathBuf, code: String) -> Result<(), String> {
    Source::from(code.as_str())
        .save(&path)
        .map_err(|error| format!("{}: {error}", path.display()))?;
    recent.add(&path);
    Ok(())
}

/// Read a µcad file, which the user chooses in an open dialog, `None` after canceling it.
#[tauri::command]
async fn open_file(
    app: tauri::AppHandle,
    recent: State<'_, RecentFiles>,
) -> Result<Option<Source>, String> {
    // The dialog blocks this thread of the async runtime, not the main thread.
    let Some(file) = app
        .dialog()
        .file()
        .add_filter("µcad", MUCAD_EXTENSIONS)
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    read_file(recent, path(file)?).map(Some)
}

/// Write the µcad `code` into a file, which the user chooses in a save dialog with the
/// proposed file `name`, e.g. `brick.mu`. Returns the path, `None` after canceling the dialog.
#[tauri::command]
async fn save_file_as(
    app: tauri::AppHandle,
    recent: State<'_, RecentFiles>,
    name: String,
    code: String,
) -> Result<Option<PathBuf>, String> {
    let Some(file) = app
        .dialog()
        .file()
        .set_file_name(&name)
        .add_filter("µcad", MUCAD_EXTENSIONS)
        .blocking_save_file()
    else {
        return Ok(None);
    };
    let path = path(file)?;
    write_file(recent, path.clone(), code)?;
    Ok(Some(path))
}

/// Save the data in the body of the request as file, e.g. an exported model, the user chooses
/// the path in a save dialog with the URI-encoded name of the header `name`, e.g. `brick.stl`.
///
/// Returns whether the file is saved, not after canceling the dialog.
#[tauri::command]
async fn save_file(app: tauri::AppHandle, request: Request<'_>) -> Result<bool, String> {
    let InvokeBody::Raw(data) = request.body() else {
        return Err("The data of the file is missing".into());
    };
    let name = request
        .headers()
        .get("name")
        .and_then(|name| name.to_str().ok())
        .map(|name| percent_decode_str(name).decode_utf8_lossy().into_owned())
        .unwrap_or_default();

    let mut dialog = app.dialog().file().set_file_name(&name);
    if let Some(extension) = Path::new(&name).extension().and_then(|e| e.to_str()) {
        dialog = dialog.add_filter(extension.to_uppercase(), &[extension]);
    }
    let Some(file) = dialog.blocking_save_file() else {
        return Ok(false);
    };
    let path = path(file)?;
    std::fs::write(&path, data).map_err(|error| format!("{}: {error}", path.display()))?;
    Ok(true)
}

/// Set the check mark of the check item `id` of the menu, e.g. `auto_format`.
#[tauri::command]
fn set_menu_checked(app: tauri::AppHandle, id: String, checked: bool) -> Result<(), String> {
    menu::set_checked(&app, &id, checked).map_err(|error| error.to_string())
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            app.manage(RecentFiles::load(app.path().app_config_dir().ok()));
            app.manage(NewFile(std::env::args().any(|arg| arg == NEW_WINDOW)));
            Ok(())
        })
        .menu(menu::menu)
        .on_menu_event(menu::on_menu_event)
        .invoke_handler(tauri::generate_handler![
            open_file,
            read_file,
            read_recent_file,
            save_file,
            save_file_as,
            set_menu_checked,
            write_file
        ])
        .run(tauri::generate_context!())
        .expect("Cannot run the µcad desktop app");
}
