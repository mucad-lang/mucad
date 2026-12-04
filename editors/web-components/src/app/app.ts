// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { errorMessage } from "../compiler/types";
import { wasmCompiler } from "../compiler/wasm";
import { Dock } from "../dock";
import type { MucadConsole } from "../elements/mucad-console";
import type { MucadDiagnostics } from "../elements/mucad-diagnostics";
import type { MucadEditor } from "../elements/mucad-editor";
import type { MucadExportButton } from "../elements/mucad-export-button";
import type { MucadNavbar } from "../elements/mucad-navbar";
import type { MucadShareMenu } from "../elements/mucad-share-menu";
import type { MucadViewer } from "../elements/mucad-viewer";
import "../elements/mucad-console";
import "../elements/mucad-diagnostics";
import "../elements/mucad-editor";
import "../elements/mucad-export-button";
import "../elements/mucad-navbar";
import "../elements/mucad-share-menu";
import "../elements/mucad-viewer";
import { examples as repositoryExamples } from "../examples";
import type { Platform } from "../platform";
import { Documents, type Example } from "../services/documents";
import * as share from "../services/share";
import { DEFAULT_THEME, chooseTheme, isThemeChoice } from "../theme";
import "../style.css";
import "./app.css";
import TEMPLATE from "./app.html?raw";

/** The time after the last edit, before the code is compiled again. */
const COMPILE_DELAY_MS = 500;

/** The options of the app. */
export interface AppOptions {
  /** The platform, e.g. `webPlatform`. */
  platform: Platform;
  /** The examples, by default the ones of the repository's `examples` folder. */
  examples?: Example[];
  /**
   * Whether the address bar has links with the code, in a browser: a shared link in the URL is
   * opened, also when it changes, the link of saved code is shown and `?example=1` opens the
   * example with the index 1.
   */
  urlLinks?: boolean;
}

/**
 * Start the µcad editor app in `root`, e.g. `document.body`, which it fills: the navigation bar
 * with the share menu above the dock with the code, the view, the diagnostics and the console,
 * which are hidden while they are empty.
 *
 * The elements have IDs, e.g. `editor`, so there is one app in a page.
 */
export async function startApp(root: HTMLElement, options: AppOptions): Promise<void> {
  const { platform, examples = repositoryExamples, urlLinks = false } = options;

  root.classList.add("mucad-app");
  root.innerHTML = TEMPLATE;
  const element = <T extends HTMLElement>(id: string) => root.querySelector(`#${id}`) as T;
  const navbar = root.querySelector("mucad-navbar") as MucadNavbar;
  const editor = element<MucadEditor>("editor");
  const viewer = element<MucadViewer>("view");
  const diagnostics = element<MucadDiagnostics>("diagnostics");
  const output = element<MucadConsole>("console");
  const exportButton = element<MucadExportButton>("export");
  const shareMenu = element<MucadShareMenu>("share");

  // The stored theme, before anything is shown.
  const storedTheme = platform.setting("theme");
  navbar.theme = isThemeChoice(storedTheme) ? storedTheme : DEFAULT_THEME;
  chooseTheme(navbar.theme);

  const dock = new Dock(
    element("dock"),
    [
      { id: "editor", title: "Code", element: editor },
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

  const compiler = await wasmCompiler();
  const session = compiler.session();
  const documents = new Documents(platform, examples);
  editor.connect(compiler, session);
  exportButton.session = session;
  exportButton.save = saveFile;
  shareMenu.compiler = compiler;
  shareMenu.platform = platform;
  shareMenu.link = encodeLink;
  shareMenu.save = saveFile;
  navbar.documents = documents;
  navbar.version = compiler.version;
  navbar.autoUpdate = platform.setting("autoUpdate") !== "false";
  navbar.autoFormat = platform.setting("autoFormat") !== "false";

  /** The pending compilation after an edit. */
  let timer: number | undefined;

  /** Whether the code has changed since it was compiled, e.g. to compile it with the button. */
  let compileModified = false;

  function setCompileModified(modified: boolean) {
    compileModified = modified;
    navbar.compileModified = modified;
  }

  /** Compile the code of the editor at once, instead of a pending compilation. */
  function compileNow() {
    clearTimeout(timer);
    void compile(editor.value);
  }

  /** Compile `code` and show its model, diagnostics and status, unless it is outdated. */
  async function compile(code: string) {
    setCompileModified(false);
    const result = await session.build(code);
    if (!result) return;
    diagnostics.diagnostics = result.diagnostics;
    output.lines = result.output;
    updatePanels();
    editor.setDiagnostics(result.diagnostics);
    viewer.show(result.geometry);
    const modelType = result.geometry.kind === "none" ? undefined : result.geometry.kind;

    navbar.setStatus(modelType ? `${modelType.toUpperCase()} model` : "Errors", !modelType);
    showModelName();
    exportButton.update(result);
  }

  /** Name the exported files after the shown document, e.g. `brick.stl` of `brick.mu`. */
  function showModelName() {
    exportButton.name = shareMenu.name = documents.modelName.replace(/\.mu$/, "");
  }

  /** Save the code of the editor as µcad file named after the shown document. */
  function downloadCode() {
    const name = documents.modelName.replace(/(\.mu)?$/, ".mu");
    void saveFile(name, new Blob([editor.value], { type: "text/plain" }));
  }

  /** Show the document `key` in the editor with its unsaved changes. */
  function showDocument(key: string) {
    editor.value = documents.show(key).code;
  }

  /** Show the document `key` from the list, compile it at once and look at the whole model. */
  function openDocument(key: string) {
    showDocument(key);
    compileNow();
    viewer.resetCamera();
  }

  /** Show an error of storing the own documents. */
  function showStoreError(error: unknown) {
    showError(`Cannot store the documents: ${errorMessage(error)}`);
  }

  /**
   * Rename the shown document: an own document is renamed, an example or shared code is copied
   * into a new own document, see `Documents::rename`.
   */
  async function renameDocument(name: string) {
    try {
      await documents.rename(name);
    } catch (error) {
      showStoreError(error);
    }
    showModelName();
    navbar.refresh();
  }

  /** Delete the own document `key` after a confirmation, the first example is shown instead. */
  async function deleteDocument(key: string) {
    const document = documents.get(key);
    if (!(await platform.confirm(`Delete "${document.name}"? It cannot be restored.`))) return;
    const shown = key === documents.shown;
    try {
      await documents.delete(key);
    } catch (error) {
      showStoreError(error);
    }
    if (shown) openDocument("0");
  }

  /**
   * Save the shown document, which compiles it, formats it with auto-format and, with
   * `urlLinks`, shows its link in the URL. An example or shared code is copied into an own
   * document.
   */
  async function save() {
    if (navbar.autoFormat) await editor.format();
    try {
      await documents.save(editor.value);
    } catch (error) {
      showStoreError(error);
    }
    compileNow();
    if (urlLinks) void updateUrl();
  }

  /** The code and the name of a shared link in the URL, without one neither code nor error. */
  async function sharedLink(): Promise<{
    code?: string;
    name?: string;
    error?: string;
  }> {
    const link = share.linkInUrl(new URL(location.href));
    if (link === undefined) return {};
    try {
      return await share.decodeLink(compiler, link);
    } catch (error) {
      return { error: errorMessage(error) };
    }
  }

  /**
   * Show the code of a shared link formatted under its `name`, e.g. `brick.mu (shared)`, or the
   * own document with its name and code, compile it and look at the whole model.
   */
  async function showSharedCode(code: string, name?: string) {
    const formatted = await compiler.format(code);
    code = formatted.success && formatted.formatted ? formatted.code : code;
    openDocument(documents.addShared(code, name));
  }

  /** Show an error, e.g. of a shared link, in front of the diagnostics of the shown code. */
  function showError(error: string) {
    diagnostics.addError(error);
    updatePanels();
  }

  /** Show the error of a shared link in front of the diagnostics of the shown code. */
  function showLinkError(error: string) {
    showError(`Cannot open the shared link: ${error}`);
  }

  /**
   * The link to the web viewer with the code of the editor and the name of the shown document
   * in its preamble, with `strip` without comments.
   *
   * Fails, e.g. for code, which is too long for a link.
   */
  function encodeLink(strip: boolean): Promise<string> {
    const name = documents.shownDocument?.sharedName;
    return compiler.encodeLink(editor.value, share.preamble(name), strip);
  }

  /**
   * Show the link of the code of the editor in the address bar, e.g. after saving, so that it
   * can be bookmarked and is opened again after a reload.
   *
   * The URL is replaced without a new entry in the history and without opening the link again.
   * Code, which is too long for a link, removes the link from the URL, which would be outdated.
   */
  async function updateUrl() {
    const url = new URL(location.href);
    url.searchParams.delete("code");
    try {
      url.hash = (await encodeLink(false)).split("#")[1];
    } catch {
      url.hash = "";
    }
    history.replaceState(null, "", url);
  }

  /** Save a file with the platform, its errors are shown. */
  async function saveFile(name: string, data: Blob) {
    try {
      await platform.saveFile(name, data);
    } catch (error) {
      showError(`Cannot save ${name}: ${errorMessage(error)}`);
    }
  }

  // The shortcuts outside of the editor, which has its own ones for saving and compiling.
  document.addEventListener("keydown", (event) => {
    if (!event.ctrlKey && !event.metaKey) return;
    switch (event.key.toLowerCase()) {
      case "e":
        event.preventDefault();
        if (!exportButton.disabled) void exportButton.export();
        break;
      case "s":
        event.preventDefault();
        void save();
        break;
      case "enter":
        event.preventDefault();
        compileNow();
        break;
      case "f":
        event.preventDefault();
        void editor.format();
        break;
    }
  });

  // Compile after each change with auto-update, otherwise with the compile button.
  editor.addEventListener("code-change", (event) => {
    const { code } = event.detail;
    documents.setCode(code);
    clearTimeout(timer);
    if (navbar.autoUpdate) {
      timer = window.setTimeout(() => void compile(code), COMPILE_DELAY_MS);
    } else {
      setCompileModified(true);
    }
    // An open share menu shows the link of the changed code.
    shareMenu.update();
  });
  editor.addEventListener("save", () => void save());
  editor.addEventListener("compile", compileNow);
  // A stepped literal is compiled at once with auto-update.
  editor.addEventListener("literal-step", () => {
    if (navbar.autoUpdate) compileNow();
  });

  // A document is compiled at once, also without auto-update, and shown as a whole.
  // Its unsaved changes are kept, when another document is shown.
  navbar.addEventListener("open-document", (event) => openDocument(event.detail.key));
  navbar.addEventListener("rename-document", (event) => void renameDocument(event.detail.name));
  navbar.addEventListener("delete-document", (event) => void deleteDocument(event.detail.key));
  navbar.addEventListener("save", () => void save());
  navbar.addEventListener("compile", compileNow);
  navbar.addEventListener("format", () => void editor.format());
  navbar.addEventListener("theme", () => {
    chooseTheme(navbar.theme);
    platform.setSetting("theme", navbar.theme);
  });
  navbar.addEventListener("auto-format", () => {
    platform.setSetting("autoFormat", String(navbar.autoFormat));
  });
  navbar.addEventListener("auto-update", () => {
    platform.setSetting("autoUpdate", String(navbar.autoUpdate));
    // Changes made without auto-update are compiled, when it is switched on.
    if (navbar.autoUpdate && compileModified) compileNow();
  });

  exportButton.addEventListener("export-error", (event) => showError(event.detail.message));
  element("download").addEventListener("click", downloadCode);
  // A clicked diagnostic is selected in the code.
  diagnostics.addEventListener("select-diagnostic", (event) => {
    dock.show("editor");
    editor.selectDiagnostic(event.detail);
  });

  // The own documents, with `urlLinks` the code of a shared link, otherwise the first example
  // or the one given by the URL, e.g. `?example=1`.
  try {
    await documents.restore();
  } catch (error) {
    showError(`Cannot restore the documents: ${errorMessage(error)}`);
  }
  const shared = urlLinks ? await sharedLink() : {};
  if (shared.code !== undefined) {
    await showSharedCode(shared.code, shared.name);
  } else {
    const index = urlLinks ? Number(new URLSearchParams(location.search).get("example")) : 0;
    showDocument(String(examples[index] ? index : 0));
    compileNow();
    if (shared.error) showLinkError(shared.error);
  }

  // A shared link opened while the app runs, e.g. pasted into the address bar.
  if (urlLinks) {
    window.addEventListener("hashchange", async () => {
      const shared = await sharedLink();
      if (shared.code !== undefined) await showSharedCode(shared.code, shared.name);
      else if (shared.error) showLinkError(shared.error);
    });
  }

  // Unsaved changes are not stored, the platform asks before they are lost, e.g. by closing.
  platform.confirmClose(() => documents.hasUnsavedChanges());
}
