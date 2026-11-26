// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! µcad desktop app: a µcad file in the editor and the viewer of the web components in a native
//! window, see `editors/web-components`, with native dialogs and files.

// No additional console window on Windows in release builds.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod menu;

use mucad_lang_base::{MUCAD_EXTENSIONS, Source};
use percent_encoding::percent_decode_str;
use std::path::{Path, PathBuf};
use tauri::ipc::{InvokeBody, Request};
use tauri_plugin_dialog::{DialogExt, FilePath};

/// The path of a file of a dialog.
fn path(path: FilePath) -> Result<PathBuf, String> {
    path.into_path().map_err(|error| error.to_string())
}

/// Read the µcad file `path`, which fails for other files, e.g. a dropped image.
#[tauri::command]
fn read_file(path: PathBuf) -> Result<Source, String> {
    let extension = path.extension().and_then(|extension| extension.to_str());
    if !extension.is_some_and(|extension| MUCAD_EXTENSIONS.contains(&extension)) {
        return Err(format!("{} is no µcad file", path.display()));
    }
    Source::load(&path).map_err(|error| format!("{}: {error}", path.display()))
}

/// Write the µcad `code` into the file `path`.
#[tauri::command]
fn write_file(path: PathBuf, code: String) -> Result<(), String> {
    Source::from(code.as_str())
        .save(&path)
        .map_err(|error| format!("{}: {error}", path.display()))
}

/// Read a µcad file, which the user chooses in an open dialog, `None` after canceling it.
#[tauri::command]
async fn open_file(app: tauri::AppHandle) -> Result<Option<Source>, String> {
    // The dialog blocks this thread of the async runtime, not the main thread.
    let Some(file) = app
        .dialog()
        .file()
        .add_filter("µcad", MUCAD_EXTENSIONS)
        .blocking_pick_file()
    else {
        return Ok(None);
    };
    read_file(path(file)?).map(Some)
}

/// Write the µcad `code` into a file, which the user chooses in a save dialog with the
/// proposed file `name`, e.g. `brick.mu`. Returns the path, `None` after canceling the dialog.
#[tauri::command]
async fn save_file_as(
    app: tauri::AppHandle,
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
    write_file(path.clone(), code)?;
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

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .menu(menu::menu)
        .on_menu_event(menu::on_menu_event)
        .invoke_handler(tauri::generate_handler![
            open_file,
            read_file,
            save_file,
            save_file_as,
            write_file
        ])
        .run(tauri::generate_context!())
        .expect("Cannot run the µcad desktop app");
}
