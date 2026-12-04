// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { listen } from "@tauri-apps/api/event";
import { getCurrentWebview } from "@tauri-apps/api/webview";
import { type DesktopApp, startDesktopApp } from "./app";
import "./style.css";

const app = await startDesktopApp(document.body);

/** The actions of the items of the menu by their IDs, see `src-tauri/src/menu.rs`. */
const MENU: Record<string, () => unknown> = {
  new: app.newFile,
  open: app.open,
  save: app.save,
  save_as: app.saveAs,
  auto_format: app.toggleAutoFormat,
  theme_dark: () => app.chooseTheme("dark"),
  theme_light: () => app.chooseTheme("light"),
  theme_system: () => app.chooseTheme("system"),
  export: app.exportModel,
  quit: app.quit,
  undo: app.undo,
  redo: app.redo,
  format: app.format,
  find: app.find,
  replace: app.replace,
  compile: app.compile,
  zoom_in: app.zoomIn,
  zoom_out: app.zoomOut,
  reset_zoom: app.resetZoom,
  reset_camera: app.resetCamera,
} satisfies Record<string, DesktopApp[keyof DesktopApp]>;

void listen<string>("menu", (event) => void MENU[event.payload]?.());

// A file dropped on the window is opened, of several files the first one.
void getCurrentWebview().onDragDropEvent((event) => {
  const [path] = event.payload.type === "drop" ? event.payload.paths : [];
  if (path) void app.openPath(path);
});
