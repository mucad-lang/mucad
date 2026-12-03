// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { getCurrentWebview } from "@tauri-apps/api/webview";
import { getCurrentWindow } from "@tauri-apps/api/window";
import {
  Dock,
  type MucadConsole,
  type MucadDiagnostics,
  type MucadEditor,
  type MucadSearchBar,
  type ThemeChoice,
  DEFAULT_THEME,
  THEME_CHOICES,
  chooseTheme,
  isThemeChoice,
  themes,
  type MucadViewer,
  errorMessage,
  examples,
  wasmCompiler,
} from "mucad-web-components";
import {
  confirm,
  openFile,
  readFile,
  readRecentFile,
  saveFile,
  saveFileAs,
  setMenuChecked,
  writeFile,
} from "./native";

/** The time after the last edit, before the code is compiled again. */
const COMPILE_DELAY_MS = 500;

/** The name of a new file, which has not been saved. */
const UNTITLED = "Untitled.mu";

/** The key of the setting Format on Save in the local storage, `false` switches it off. */
const AUTO_FORMAT = "autoFormat";

/** The key of the chosen theme in the local storage, e.g. `system`. */
const THEME = "theme";

/** The key of the zoom of the UI in the local storage. */
const ZOOM = "zoom";

/** The zoom levels of the UI, like in browsers, `1` is the actual size. */
const ZOOM_LEVELS = [0.5, 0.67, 0.75, 0.8, 0.9, 1, 1.1, 1.25, 1.5, 1.75, 2, 2.5, 3];

/**
 * The dock with the panels of the code below its search bar, the view, the diagnostics and the
 * console.
 */
const TEMPLATE = `
<main id="dock"></main>
<div hidden>
  <div id="code" class="panel code">
    <mucad-search-bar id="search"></mucad-search-bar>
    <mucad-editor id="editor"></mucad-editor>
  </div>
  <mucad-viewer id="view" class="panel"></mucad-viewer>
  <mucad-diagnostics id="diagnostics" class="panel"></mucad-diagnostics>
  <mucad-console id="console" class="panel"></mucad-console>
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
  /**
   * Save the file, a new file as the file, which the user chooses, formatted with Format on
   * Save.
   */
  save(): Promise<void>;
  /** Save the code as the file, which the user chooses, formatted with Format on Save. */
  saveAs(): Promise<void>;
  /** Switch Format on Save on or off, which is stored. */
  toggleAutoFormat(): void;
  /** Change the theme, e.g. to `system`, which is stored. */
  chooseTheme(choice: ThemeChoice): void;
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
  /** Open or close the search in the code. */
  find(): void;
  /** Open or close the search in the code with replacing. */
  replace(): void;
  /** Zoom into the UI, its text and its panels, one level. */
  zoomIn(): void;
  /** Zoom out of the UI one level. */
  zoomOut(): void;
  /** Show the UI in its actual size. */
  resetZoom(): void;
  /** Look at the whole model. */
  resetCamera(): void;
}

/** The code of an open file and its path, unless it is new. */
interface OpenFile {
  path?: string;
  code: string;
}

/**
 * Start the desktop app in `root`, e.g. `document.body`, which it fills: one µcad file in the
 * editor, its model in the viewer, its diagnostics and its printed lines in a dock, which hides
 * them while they are empty. It starts with the most recent file, which is opened or saved, or
 * without one with a new file, whose code is a random example of the repository as start code.
 */
export async function startDesktopApp(root: HTMLElement): Promise<DesktopApp> {
  root.classList.add("mucad-app");
  root.innerHTML = TEMPLATE;
  const element = <T extends HTMLElement>(id: string) => root.querySelector(`#${id}`) as T;
  const editor = element<MucadEditor>("editor");
  const search = element<MucadSearchBar>("search");
  search.editor = editor;
  const viewer = element<MucadViewer>("view");
  const diagnostics = element<MucadDiagnostics>("diagnostics");
  const output = element<MucadConsole>("console");
  const dock = new Dock(
    element("dock"),
    [
      { id: "editor", title: "Code", element: element("code") },
      { id: "view", title: "View", element: viewer },
      { id: "diagnostics", title: "Diagnostics", element: diagnostics },
      { id: "console", title: "Console", element: output },
    ],
    "view",
  );

  /** Hide the diagnostics and the console while they are empty. */
  function updatePanels() {
    dock.setVisible("diagnostics", !diagnostics.empty);
    dock.setVisible("console", !output.empty);
  }
  updatePanels();

  /**
   * Change the theme to `choice`, also of the window, e.g. of its native dialogs, and show it in
   * the menu.
   */
  function applyTheme(choice: ThemeChoice) {
    chooseTheme(choice);
    // The window follows the system without a theme.
    const windowTheme = choice === "system" ? null : themes[choice].dark ? "dark" : "light";
    getCurrentWindow()
      .setTheme(windowTheme)
      .catch((error) => showError(errorMessage(error)));
    for (const other of THEME_CHOICES) {
      setMenuChecked(`theme_${other}`, other === choice).catch((error) =>
        showError(errorMessage(error)),
      );
    }
  }
  // The stored theme, before the compiler is loaded.
  const storedTheme = localStorage.getItem(THEME);
  applyTheme(isThemeChoice(storedTheme) ? storedTheme : DEFAULT_THEME);

  const compiler = await wasmCompiler();
  const session = compiler.session();
  editor.connect(compiler, session);
  // The export of the menu, which is not shown as button.
  const exporter = document.createElement("mucad-export-button");
  exporter.session = session;
  exporter.save = saveFile;
  exporter.addEventListener("export-error", (event) => showError(event.detail.message));
  // A clicked diagnostic is selected in the code.
  diagnostics.addEventListener("select-diagnostic", (event) => {
    dock.show("editor");
    editor.selectDiagnostic(event.detail);
  });

  /** The open file and its saved code. */
  let file: OpenFile = { code: "" };
  /** The pending compilation after an edit. */
  let timer: number | undefined;
  /** Whether the camera looks at the whole model after the next compilation, e.g. of a new file. */
  let fitView = false;
  /** Whether the code is formatted, before it is saved, by default on like in the web app. */
  let autoFormat = localStorage.getItem(AUTO_FORMAT) !== "false";

  /** Show the setting Format on Save in the menu. */
  function updateAutoFormat() {
    setMenuChecked("auto_format", autoFormat).catch((error) => showError(errorMessage(error)));
  }
  updateAutoFormat();

  /** The zoom of the UI, one of the zoom levels. */
  let zoom = Number(localStorage.getItem(ZOOM) ?? 1);
  if (!ZOOM_LEVELS.includes(zoom)) zoom = 1;

  /** Zoom the UI to `level`, e.g. `1.25`, and store its zoom. */
  function setZoom(level: number) {
    zoom = level;
    localStorage.setItem(ZOOM, String(zoom));
    getCurrentWebview()
      .setZoom(zoom)
      .catch((error) => showError(errorMessage(error)));
  }

  /** Zoom the UI by `steps` levels, negative to zoom out, at most to the first or last level. */
  function zoomBy(steps: number) {
    const level = ZOOM_LEVELS.indexOf(zoom) + steps;
    setZoom(ZOOM_LEVELS[Math.max(0, Math.min(level, ZOOM_LEVELS.length - 1))] ?? 1);
  }
  if (zoom !== 1) setZoom(zoom);

  /** The code to save, formatted with Format on Save. */
  async function codeToSave(): Promise<string> {
    if (autoFormat) await editor.format();
    return editor.value;
  }

  /**
   * Undo or redo the last edit of the code, or of the text in the search bar, which has the focus.
   * The shortcuts of the menu get the keys before the inputs of the search bar.
   */
  function undoRedo(command: "undo" | "redo") {
    if (document.activeElement === search) document.execCommand(command);
    else editor.editor.trigger("menu", command, null);
  }

  /** Open or close the search, with replacing with `replace`, in front of the code. */
  function toggleSearch(replace: boolean) {
    dock.show("editor");
    search.toggle(replace);
  }

  /** The name of the file, e.g. `brick.mu`. */
  const name = () => file.path?.split(/[\\/]/).pop() ?? UNTITLED;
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
    diagnostics.diagnostics = result.diagnostics;
    output.lines = result.output;
    updatePanels();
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
    diagnostics.addError(error);
    updatePanels();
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
      const code = await codeToSave();
      await writeFile(file.path, code);
      file = { path: file.path, code };
      updateTitle();
    }),
    saveAs: shown(async () => {
      const code = await codeToSave();
      const path = await saveFileAs(name(), code);
      if (!path) return;
      file = { path, code };
      updateTitle();
    }),
    chooseTheme: (choice) => {
      localStorage.setItem(THEME, choice);
      applyTheme(choice);
    },
    toggleAutoFormat: () => {
      autoFormat = !autoFormat;
      localStorage.setItem(AUTO_FORMAT, String(autoFormat));
      updateAutoFormat();
    },
    exportModel: () => exporter.export(),
    quit: () => getCurrentWindow().close(),
    undo: () => undoRedo("undo"),
    redo: () => undoRedo("redo"),
    compile: compileNow,
    format: () => editor.format(),
    find: () => toggleSearch(false),
    replace: () => toggleSearch(true),
    zoomIn: () => zoomBy(1),
    zoomOut: () => zoomBy(-1),
    resetZoom: () => setZoom(1),
    resetCamera: () => viewer.resetCamera(),
  };

  // Ctrl++ (or Ctrl+=) and Ctrl+- zoom the UI, unless the focused viewer zooms its camera with
  // them, which prevents their default.
  window.addEventListener("keydown", (event) => {
    if (event.defaultPrevented || !(event.ctrlKey || event.metaKey) || event.altKey) return;
    if (event.key === "+" || event.key === "=") app.zoomIn();
    else if (event.key === "-") app.zoomOut();
    else return;
    event.preventDefault();
  });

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

  const recent = await readRecentFile();
  const example = examples[Math.floor(Math.random() * examples.length)];
  show(recent ?? { code: example?.code ?? "" });
  return app;
}
