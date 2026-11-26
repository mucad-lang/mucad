// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Dock,
  type MucadEditor,
  type MucadViewer,
  errorMessage,
  examples,
  wasmCompiler,
} from "mucad-web-components";
import { confirm, openFile, readFile, saveFile, saveFileAs, writeFile } from "./native";

/** The time after the last edit, before the code is compiled again. */
const COMPILE_DELAY_MS = 500;

/** The name of a new file, which has not been saved. */
const UNTITLED = "Untitled.mu";

/** The dock with the panels of the code, the view and the diagnostics. */
const TEMPLATE = `
<main id="dock"></main>
<div hidden>
  <mucad-editor id="editor" class="panel"></mucad-editor>
  <mucad-viewer id="view" class="panel"></mucad-viewer>
  <pre id="diagnostics" class="panel"></pre>
</div>
`;

/** The actions of the desktop app, e.g. of its menu. */
export interface DesktopApp {
  /** Edit a new file, after asking to discard the unsaved changes. */
  newFile(): Promise<void>;
  /** Open a file, which the user chooses, after asking to discard the unsaved changes. */
  open(): Promise<void>;
  /** Open the file `path`, e.g. a dropped file, after asking to discard the unsaved changes. */
  openPath(path: string): Promise<void>;
  /** Save the file, a new file as the file, which the user chooses. */
  save(): Promise<void>;
  /** Save the code as the file, which the user chooses. */
  saveAs(): Promise<void>;
  /** Export the model, e.g. as STL. */
  exportModel(): Promise<void>;
  /** Close the window, after asking to discard the unsaved changes. */
  quit(): Promise<void>;
  /** Undo the last edit of the code. */
  undo(): void;
  /** Redo the last undone edit of the code. */
  redo(): void;
  /** Compile the code at once. */
  compile(): void;
  /** Format the code. */
  format(): Promise<void>;
  /** Look at the whole model. */
  resetCamera(): void;
}

/** The code of an open file, its path, unless it is new, and its name, e.g. of an example. */
interface OpenFile {
  path?: string;
  name?: string;
  code: string;
}

/**
 * Start the desktop app in `root`, e.g. `document.body`, which it fills: one µcad file in the
 * editor, its model in the viewer and its diagnostics, in a dock. It starts with a random
 * example of the repository as template of a new file.
 */
export async function startDesktopApp(root: HTMLElement): Promise<DesktopApp> {
  root.classList.add("mucad-app");
  root.innerHTML = TEMPLATE;
  const element = <T extends HTMLElement>(id: string) => root.querySelector(`#${id}`) as T;
  const editor = element<MucadEditor>("editor");
  const viewer = element<MucadViewer>("view");
  const diagnostics = element<HTMLPreElement>("diagnostics");
  new Dock(
    element("dock"),
    [
      { id: "editor", title: "Code", element: editor },
      { id: "view", title: "View", element: viewer },
      { id: "diagnostics", title: "Diagnostics", element: diagnostics },
    ],
    "view",
  );

  const compiler = await wasmCompiler();
  const session = compiler.session();
  editor.connect(compiler, session);
  // The export of the menu, which is not shown as button.
  const exporter = document.createElement("mucad-export-button");
  exporter.session = session;
  exporter.save = saveFile;
  exporter.addEventListener("export-error", (event) => showError(event.detail.message));

  /** The open file and its saved code. */
  let file: OpenFile = { code: "" };
  /** The pending compilation after an edit. */
  let timer: number | undefined;
  /** Whether the camera looks at the whole model after the next compilation, e.g. of a new file. */
  let fitView = false;

  /** The name of the file, e.g. `brick.mu`. */
  const name = () => file.path?.split(/[\\/]/).pop() ?? file.name ?? UNTITLED;
  /** Whether the code has unsaved changes. */
  const modified = () => editor.value !== file.code;

  /** Show the name of the file in the title, with `●` for unsaved changes. */
  function updateTitle() {
    void getCurrentWindow().setTitle(`${modified() ? "● " : ""}${name()} – µcad`);
  }

  /** Compile `code` and show its model and diagnostics, unless it is outdated. */
  async function compile(code: string) {
    const result = await session.build(code);
    if (!result) return;
    diagnostics.textContent = result.report;
    diagnostics.classList.toggle("error", !result.success);
    editor.setDiagnostics(result.diagnostics);
    viewer.show(result.geometry);
    if (fitView) {
      fitView = false;
      viewer.resetCamera();
    }
    exporter.name = name().replace(/\.[^.]*$/, "");
    exporter.update(result);
  }

  function compileNow() {
    clearTimeout(timer);
    void compile(editor.value);
  }

  /** Show an error, e.g. of saving, in front of the diagnostics. */
  function showError(error: string) {
    diagnostics.textContent = `${error}\n\n${diagnostics.textContent}`;
    diagnostics.classList.add("error");
  }

  /** Edit `opened`, compile it and look at its whole model. */
  function show(opened: OpenFile) {
    file = opened;
    editor.value = opened.code;
    updateTitle();
    fitView = true;
    compileNow();
  }

  /** Whether the unsaved changes may be discarded, the user is asked, if there are any. */
  async function discardChanges(): Promise<boolean> {
    return !modified() || confirm(`Discard the unsaved changes of ${name()}?`);
  }

  /** `action`, whose errors are shown, e.g. of reading a file. */
  const shown =
    <A extends unknown[]>(action: (...args: A) => Promise<void>) =>
    async (...args: A) => {
      try {
        await action(...args);
      } catch (error) {
        showError(errorMessage(error));
      }
    };

  const app: DesktopApp = {
    newFile: shown(async () => {
      if (await discardChanges()) show({ code: "" });
    }),
    open: shown(async () => {
      if (!(await discardChanges())) return;
      const opened = await openFile();
      if (opened) show(opened);
    }),
    openPath: shown(async (path: string) => {
      if (await discardChanges()) show(await readFile(path));
    }),
    save: shown(async () => {
      if (!file.path) return app.saveAs();
      const code = editor.value;
      await writeFile(file.path, code);
      file = { path: file.path, code };
      updateTitle();
    }),
    saveAs: shown(async () => {
      const code = editor.value;
      const path = await saveFileAs(name(), code);
      if (!path) return;
      file = { path, code };
      updateTitle();
    }),
    exportModel: () => exporter.export(),
    quit: () => getCurrentWindow().close(),
    undo: () => editor.editor.trigger("menu", "undo", null),
    redo: () => editor.editor.trigger("menu", "redo", null),
    compile: compileNow,
    format: () => editor.format(),
    resetCamera: () => viewer.resetCamera(),
  };

  // Compile after each change, at once with Ctrl+Enter or a stepped literal.
  editor.addEventListener("code-change", (event) => {
    updateTitle();
    clearTimeout(timer);
    timer = window.setTimeout(() => void compile(event.detail.code), COMPILE_DELAY_MS);
  });
  editor.addEventListener("compile", compileNow);
  editor.addEventListener("literal-step", compileNow);
  editor.addEventListener("save", () => void app.save());

  // The window is closed after asking to discard the unsaved changes.
  void getCurrentWindow().onCloseRequested(async (event) => {
    if (!(await discardChanges())) event.preventDefault();
  });

  show(examples[Math.floor(Math.random() * examples.length)] ?? { code: "" });
  return app;
}
