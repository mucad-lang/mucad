// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

/** The native functions of the desktop app: files and dialogs, by the Rust commands. */

import { invoke } from "@tauri-apps/api/core";
import { ask } from "@tauri-apps/plugin-dialog";

/** A µcad file: its path and its code. */
export interface File {
  path: string;
  code: string;
}

/** A `Source` of `mucad_lang_base` of a file, as serde serializes it. */
interface Source {
  location: { kind: { Path: string } };
  code: { inner: string };
}

/** The file of a source. */
function file({ location, code }: Source): File {
  return { path: location.kind.Path, code: code.inner };
}

/** Ask the user with a native dialog. */
export function confirm(message: string): Promise<boolean> {
  return ask(message, { title: "µcad", kind: "warning" });
}

/** Read a µcad file, which the user chooses in an open dialog, `null` after canceling it. */
export async function openFile(): Promise<File | null> {
  const source = await invoke<Source | null>("open_file");
  return source && file(source);
}

/** Read the µcad file `path`, e.g. of a dropped file. */
export async function readFile(path: string): Promise<File> {
  return file(await invoke<Source>("read_file", { path }));
}

/** Read the most recent file, which can be read, `null` if there is none. */
export async function readRecentFile(): Promise<File | null> {
  const source = await invoke<Source | null>("read_recent_file");
  return source && file(source);
}

/** Set the check mark of the check item `id` of the menu, e.g. `auto_format`. */
export function setMenuChecked(id: string, checked: boolean): Promise<void> {
  return invoke("set_menu_checked", { id, checked });
}

/** Write `code` into the µcad file `path`. */
export function writeFile(path: string, code: string): Promise<void> {
  return invoke("write_file", { path, code });
}

/**
 * Write `code` into a µcad file, which the user chooses in a save dialog with the proposed file
 * `name`. Returns its path, `null` after canceling the dialog.
 */
export function saveFileAs(name: string, code: string): Promise<string | null> {
  return invoke("save_file_as", { name, code });
}

/**
 * Save `data` as file, e.g. an exported model, the user chooses the path in a save dialog with
 * the proposed file `name`, e.g. `brick.stl`. The file is not saved after canceling it.
 */
export async function saveFile(name: string, data: Blob) {
  await invoke("save_file", new Uint8Array(await data.arrayBuffer()), {
    // Header values are ASCII.
    headers: { name: encodeURIComponent(name) },
  });
}
