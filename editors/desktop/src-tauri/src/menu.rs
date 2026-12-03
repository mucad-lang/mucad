// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

//! The standard menu of the desktop app, like in OpenSCAD: File, Edit, Design, View and Help.
//! On macOS, About and Quit are in the menu of the app in front of them.
//!
//! The items of the actions of the app are sent as event `menu` with their ID to the frontend,
//! e.g. `save`, also of the setting Format on Save and of the themes, whose check marks the
//! frontend sets, see [`set_checked`]. Cut, copy, paste and select all are native, the links of
//! Help are opened in the browser, New Window starts another process of the app.

use tauri::{
    AppHandle, Emitter, Runtime,
    menu::{
        AboutMetadata, CheckMenuItem, IsMenuItem, Menu, MenuEvent, MenuItem, PredefinedMenuItem,
        Submenu,
    },
};
use tauri_plugin_opener::OpenerExt;

/// The documentation of µcad, opened by Help.
const DOCUMENTATION_URL: &str = "https://docs.mucad.org/latest/tutorials";

/// The issues of µcad, opened by Help to report a bug.
const ISSUES_URL: &str = "https://codeberg.org/mucad/mucad/issues";

/// The menu of the app.
pub fn menu<R: Runtime>(app: &AppHandle<R>) -> tauri::Result<Menu<R>> {
    let item = |id: &str, text: &str, accelerator: Option<&str>| {
        MenuItem::with_id(app, id, text, true, accelerator)
    };
    let separator = || PredefinedMenuItem::separator(app);
    let about = PredefinedMenuItem::about(
        app,
        Some("About µcad"),
        Some(AboutMetadata {
            name: Some("µcad".into()),
            version: Some(app.package_info().version.to_string()),
            comments: Some("A CAD programming language for everybody".into()),
            website: Some("https://mucad.org".into()),
            license: Some("AGPL-3.0-or-later".into()),
            ..Default::default()
        }),
    )?;

    let quit = item("quit", "Quit", Some("CmdOrCtrl+Q"))?;
    // macOS shows About and Quit in the menu of the app.
    let mac = cfg!(target_os = "macos");

    let mut file_items: Vec<&dyn IsMenuItem<R>> = Vec::new();
    let (new, new_window, open) = (
        item("new", "New", Some("CmdOrCtrl+N"))?,
        item("new_window", "New Window", Some("CmdOrCtrl+Shift+N"))?,
        item("open", "Open…", Some("CmdOrCtrl+O"))?,
    );
    let (save, save_as) = (
        item("save", "Save", Some("CmdOrCtrl+S"))?,
        item("save_as", "Save As…", Some("CmdOrCtrl+Shift+S"))?,
    );
    let export = item("export", "Export…", Some("CmdOrCtrl+E"))?;
    let separators = [separator()?, separator()?, separator()?];
    file_items.extend([
        &new as &dyn IsMenuItem<R>,
        &new_window,
        &open,
        &separators[0],
        &save,
        &save_as,
    ]);
    file_items.extend([&separators[1] as &dyn IsMenuItem<R>, &export]);
    if !mac {
        file_items.extend([&separators[2] as &dyn IsMenuItem<R>, &quit]);
    }
    let file = Submenu::with_items(app, "File", true, &file_items)?;
    let edit = Submenu::with_items(
        app,
        "Edit",
        true,
        &[
            &item("undo", "Undo", Some("CmdOrCtrl+Z"))?,
            &item("redo", "Redo", Some("CmdOrCtrl+Shift+Z"))?,
            &separator()?,
            &PredefinedMenuItem::cut(app, None)?,
            &PredefinedMenuItem::copy(app, None)?,
            &PredefinedMenuItem::paste(app, None)?,
            &PredefinedMenuItem::select_all(app, None)?,
            &separator()?,
            &item("find", "Find", Some("CmdOrCtrl+F"))?,
            // Cmd+H hides the app on macOS.
            &item(
                "replace",
                "Replace",
                Some(if mac { "Cmd+Alt+F" } else { "Ctrl+H" }),
            )?,
            &separator()?,
            &item("format", "Format", Some("CmdOrCtrl+Shift+F"))?,
            &CheckMenuItem::with_id(
                app,
                "auto_format",
                "Format on Save",
                true,
                true,
                None::<&str>,
            )?,
        ],
    )?;
    let design = Submenu::with_items(
        app,
        "Design",
        true,
        &[&item("compile", "Compile", Some("F5"))?],
    )?;
    // The frontend sets the check mark of the chosen theme.
    let theme_item = |id: &str, text: &str| {
        CheckMenuItem::with_id(app, id, text, true, id == "theme_dark", None::<&str>)
    };
    let theme = Submenu::with_items(
        app,
        "Theme",
        true,
        &[
            &theme_item("theme_dark", "Dark")?,
            &theme_item("theme_light", "Light")?,
            &theme_item("theme_system", "System")?,
        ],
    )?;
    let view = Submenu::with_items(
        app,
        "View",
        true,
        &[
            // Ctrl++ and Ctrl+- are no accelerators, which the viewer would not get to zoom the
            // camera, the frontend handles them.
            &item("zoom_in", "Zoom UI In", None)?,
            &item("zoom_out", "Zoom UI Out", None)?,
            &item("reset_zoom", "Reset UI Zoom", Some("CmdOrCtrl+0"))?,
            &separator()?,
            &theme,
            &separator()?,
            &item("reset_camera", "Reset Camera", None)?,
        ],
    )?;
    let (documentation, report_bug, help_separator) = (
        item("documentation", "Documentation", None)?,
        item("report_bug", "Report a Bug", None)?,
        separator()?,
    );
    let mut help_items: Vec<&dyn IsMenuItem<R>> = vec![&documentation, &report_bug];
    if !mac {
        help_items.extend([&help_separator as &dyn IsMenuItem<R>, &about]);
    }
    let help = Submenu::with_items(app, "Help", true, &help_items)?;

    let app_separator = separator()?;
    let app_menu = match mac {
        true => Some(Submenu::with_items(
            app,
            "µcad",
            true,
            &[&about, &app_separator, &quit],
        )?),
        false => None,
    };
    let mut menus: Vec<&dyn IsMenuItem<R>> = Vec::new();
    if let Some(app_menu) = &app_menu {
        menus.push(app_menu);
    }
    menus.extend([&file as &dyn IsMenuItem<R>, &edit, &design, &view, &help]);
    Menu::with_items(app, &menus)
}

/// Set the check mark of the check item `id` of a menu of the app, e.g. `auto_format`, also in
/// a submenu of a menu, e.g. `theme_dark` in View → Theme.
pub fn set_checked<R: Runtime>(app: &AppHandle<R>, id: &str, checked: bool) -> tauri::Result<()> {
    let Some(menu) = app.menu() else {
        return Ok(());
    };
    let mut items = menu.items()?;
    while let Some(item) = items.pop() {
        if let Some(submenu) = item.as_submenu() {
            items.extend(submenu.items()?);
        } else if let Some(check) = item.as_check_menuitem()
            && check.id() == id
        {
            check.set_checked(checked)?;
        }
    }
    Ok(())
}

/// Open the links of Help in the browser, start the process of a new window, send the other
/// items to the frontend.
pub fn on_menu_event<R: Runtime>(app: &AppHandle<R>, event: MenuEvent) {
    let url = match event.id().as_ref() {
        "new_window" => {
            if let Err(error) = crate::new_window() {
                eprintln!("Cannot open a new window: {error}");
            }
            return;
        }
        "documentation" => DOCUMENTATION_URL,
        "report_bug" => ISSUES_URL,
        id => {
            if let Err(error) = app.emit("menu", id) {
                eprintln!("Cannot send the menu item {id}: {error}");
            }
            return;
        }
    };
    if let Err(error) = app.opener().open_url(url, None::<&str>) {
        eprintln!("Cannot open {url}: {error}");
    }
}
