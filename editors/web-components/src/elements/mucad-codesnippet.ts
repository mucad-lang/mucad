// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Compiler, CompilerSession, Geometry } from "../compiler/types";
import { errorMessage } from "../compiler/types";
import { wasmCompiler } from "../compiler/wasm";
import { MucadElement, defineElement, fetchText, nextFrame, whenVisible } from "./element";
import type { MucadEditor } from "./mucad-editor";
import type { MucadExportButton } from "./mucad-export-button";
import type { MucadViewer } from "./mucad-viewer";
import "./mucad-editor";
import "./mucad-export-button";
import "./mucad-viewer";

/**
 * The layouts of a code snippet, also by their index, e.g. `layout="2"` for `split-wide`:
 *
 * 0. `auto`: `split-wide` for short code, `viewer-bottom` for long code,
 * 1. `split`: the code on the left half, the model on the right half,
 * 2. `split-wide`: the code on the left two thirds, the model on the right third,
 * 3. `viewer-top`: the model above the code,
 * 4. `viewer-bottom`: the model below the code,
 * 5. `viewer-only`: only the model,
 * 6. `code-only`: only the code.
 */
export const LAYOUTS = [
  "auto",
  "split",
  "split-wide",
  "viewer-top",
  "viewer-bottom",
  "viewer-only",
  "code-only",
] as const;

/** A layout of a code snippet, see {@link LAYOUTS}. */
export type Layout = (typeof LAYOUTS)[number];

/** The most lines of code, whose model is beside it in the layout `auto`. */
const AUTO_SPLIT_LINES = 12;

/** The height of the buttons below the code in pixels, like the code. */
const BUTTON_HEIGHT = 24;

/** The space around the buttons below the code in pixels. */
const BUTTON_MARGIN = 6;

/**
 * The styles in the shadow root: the code, its model and its log in the layout of the snippet,
 * with the colors of the µcad theme, also on pages without them, in pixels like the code.
 */
const STYLE = `
:host {
  display: block;
  margin: 1rem 0;
}

.snippet {
  display: grid;
  grid-template: "code" auto "log" auto / minmax(0, 1fr);
  border: 1px solid var(--darker);
  background: var(--primary);
}

.snippet.model.split {
  grid-template: "code viewer" auto "log log" auto / minmax(0, 1fr) minmax(0, 1fr);
}

.snippet.model.split-wide {
  grid-template: "code viewer" auto "log log" auto / minmax(0, 2fr) minmax(0, 1fr);
}

.snippet.model.viewer-top {
  grid-template: "viewer" 320px "code" auto "log" auto / minmax(0, 1fr);
}

.snippet.model.viewer-bottom {
  grid-template: "code" auto "viewer" 320px "log" auto / minmax(0, 1fr);
}

.snippet.model.viewer-only {
  grid-template: "viewer" 320px "log" auto / minmax(0, 1fr);
}

.snippet.model.viewer-only .code {
  display: none;
}

.code {
  grid-area: code;
  position: relative;
  min-width: 0;
}

::slotted(*) {
  display: block;
}

mucad-viewer {
  grid-area: viewer;
  min-height: 200px;
}

.split mucad-viewer,
.split-wide mucad-viewer {
  border-left: 1px solid var(--darker);
}

.viewer-top mucad-viewer {
  border-bottom: 1px solid var(--darker);
}

.viewer-bottom mucad-viewer {
  border-top: 1px solid var(--darker);
}

/* The export on the bottom left and the link to the playground on the bottom right. */
.actions {
  position: absolute;
  left: ${BUTTON_MARGIN}px;
  right: ${BUTTON_MARGIN}px;
  bottom: ${BUTTON_MARGIN}px;
  z-index: 1;
  display: flex;
  justify-content: space-between;
  /* The buttons in pixels like the code. */
  --button-height: ${BUTTON_HEIGHT}px;
  --button-padding: 0 8px;
  --button-font: 13px system-ui, sans-serif;
}

.play {
  margin-left: auto;
}

.actions button:hover,
.play:hover {
  background: var(--signal);
  color: var(--primary);
}

.log {
  grid-area: log;
  margin: 0;
  padding: 0.5rem;
  border-top: 1px solid var(--darker);
  overflow-x: auto;
  color: var(--bright);
  font: 0.8rem monospace;
  white-space: pre-wrap;
}

.log.error {
  color: var(--complementary);
}

[hidden] {
  display: none;
}
`;

/**
 * `<mucad-codesnippet>`: µcad code in a read-only editor, e.g. in the documentation, with the
 * model of the code in a viewer, if it has a model, and the errors and warnings of the code in
 * a log below.
 *
 * The code is the text content of the element, or the file of its attribute `src` relative to
 * the page. It is loaded and compiled, when the snippet becomes visible, all snippets and
 * viewers of a page share one compiler. Below the code, a button on
 * the left exports its model, if it has one, and a link on the right opens it in the
 * playground, if the code is not too long for a link.
 *
 * ```html
 * <mucad-codesnippet layout="viewer-top">std::geo2d::Circle(r = 10mm);</mucad-codesnippet>
 * <mucad-codesnippet src="brick.mu"></mucad-codesnippet>
 * ```
 *
 * Attributes:
 * - `src`: the file of the code, e.g. `brick.mu`,
 * - `layout` of the code and the model, see {@link LAYOUTS}, by default `auto`,
 * - `name` of the exported files, by default `model`,
 * - `model`, which the snippet sets, while it shows a model.
 */
export class MucadCodeSnippet extends MucadElement {
  static observedAttributes = ["layout", "src"];

  /** The compiler, by default the one in WebAssembly. */
  compiler?: Compiler;

  private code = "";
  /** The session, which keeps the model to export it. */
  private session?: CompilerSession;
  private snippet?: HTMLDivElement;
  private editor?: MucadEditor;
  private viewer?: MucadViewer;
  private log?: HTMLPreElement;
  private play?: HTMLAnchorElement;
  private exportButton?: MucadExportButton;
  /** The geometry of the model of the code, `undefined` without model. */
  private geometry?: Geometry;
  /** Cancels the loading, when the snippet becomes visible. */
  private cancelLoad?: () => void;
  /** Whether the code has been compiled, e.g. after the snippet became visible. */
  private loaded = false;

  protected connected() {
    if (!this.loaded) {
      this.cancelLoad?.();
      this.cancelLoad = whenVisible(this, () => void this.load());
    }
  }

  disconnectedCallback() {
    this.cancelLoad?.();
  }

  attributeChangedCallback(name: string) {
    // The code of another file is loaded at once, if the code has been loaded.
    if (name === "src" && this.loaded) void this.load();
    else void this.showModel();
  }

  /** The layout of the snippet, `auto` by the number of lines of the code. */
  get layout(): Exclude<Layout, "auto"> {
    const value = this.getAttribute("layout") ?? "auto";
    const layout =
      LAYOUTS.find((layout) => layout === value) ?? LAYOUTS[Number(value)] ?? "auto";
    if (layout !== "auto") return layout;
    return this.code.split("\n").length <= AUTO_SPLIT_LINES ? "split-wide" : "viewer-bottom";
  }

  /**
   * Replace the code by the editor with the export and the link to the playground, and the
   * log, the viewer is added for a model.
   */
  protected create() {
    this.code = trimCode(this.textContent ?? "");
    this.textContent = "";
    this.snippet = document.createElement("div");
    this.snippet.className = "snippet";
    const code = document.createElement("div");
    code.className = "code";
    const slot = document.createElement("slot");
    slot.name = "editor";
    const actions = document.createElement("div");
    actions.className = "actions";
    actions.append(this.createExportButton(), this.createPlayLink());
    code.append(slot, actions);
    this.log = document.createElement("pre");
    this.log.className = "log";
    this.log.hidden = true;
    this.snippet.append(code, this.log);
    this.createShadow(STYLE).append(this.snippet);

    // The editor is in the light DOM, because Monaco adds its styles to the document.
    const editor = (this.editor = document.createElement("mucad-editor"));
    editor.slot = "editor";
    this.append(editor);
    readOnly(editor);
    editor.value = this.code;
  }

  /** The button, which exports the model, its errors are shown in the log. */
  private createExportButton(): MucadExportButton {
    const button = (this.exportButton = document.createElement("mucad-export-button"));
    button.name = this.getAttribute("name") ?? "model";
    button.hidden = true;
    button.addEventListener("export-error", (event) => this.showLog(event.detail.message, true));
    return button;
  }

  /** The link, which opens the code in the playground. */
  private createPlayLink(): HTMLAnchorElement {
    const link = (this.play = document.createElement("a"));
    link.className = "play button";
    link.textContent = "Edit";
    link.title = "Edit the code in the playground";
    link.target = "_blank";
    link.rel = "noopener";
    link.hidden = true;
    return link;
  }

  /**
   * Load the code of the file `src`, if there is one, compile the code and show its model, if
   * there is one, and its diagnostics.
   */
  private async load() {
    this.loaded = true;
    try {
      const src = this.getAttribute("src");
      if (src) {
        this.code = trimCode(await fetchText(src));
        if (this.editor) this.editor.value = this.code;
      }
      const compiler = (this.compiler ??= await wasmCompiler());
      void this.linkPlayground(compiler);
      const session = (this.session ??= compiler.session());
      const result = await session.build(this.code);
      if (!result) return;
      this.editor?.setDiagnostics(result.diagnostics);
      if (this.exportButton) {
        this.exportButton.session = session;
        this.exportButton.update(result);
        this.exportButton.hidden = this.exportButton.disabled;
      }
      this.geometry = result.geometry.kind === "none" ? undefined : result.geometry;
      this.showLog(result.report, !result.success);
    } catch (error) {
      this.geometry = undefined;
      this.showLog(errorMessage(error), true);
    }
    await this.showModel();
  }

  /** Show the link to the playground with the code, unless it is too long for a link. */
  private async linkPlayground(compiler: Compiler) {
    if (!this.play) return;
    try {
      this.play.href = await compiler.encodeLink(this.code, {}, false);
      this.play.hidden = false;
    } catch {
      this.play.hidden = true;
    }
  }

  /**
   * Show the model in the layout, a viewer is only created for a model, because each viewer
   * has a WebGL context, whose number is limited.
   */
  private async showModel() {
    if (!this.snippet) return;
    const layout = this.layout;
    this.snippet.className = `snippet ${layout}`;
    const model = !!this.geometry && layout !== "code-only";
    this.snippet.classList.toggle("model", model);
    this.toggleAttribute("model", model);
    if (!model || !this.geometry) {
      // The WebGL context of the viewer is freed, its number is limited.
      this.viewer?.dispose();
      this.viewer?.remove();
      this.viewer = undefined;
      return;
    }
    if (!this.viewer) {
      this.viewer = document.createElement("mucad-viewer");
      this.log?.before(this.viewer);
      // The camera is fitted to the size of the viewer, after it is laid out.
      await nextFrame();
    }
    if (this.geometry) this.viewer?.show(this.geometry);
  }

  /** Show the log, if there is a `report`, as error, if `error`. */
  private showLog(report: string, error: boolean) {
    if (!this.log) return;
    this.log.textContent = report.trim();
    this.log.classList.toggle("error", error);
    this.log.hidden = !this.log.textContent;
  }
}

/** The code without the line breaks and spaces around it, e.g. of a code block. */
function trimCode(code: string): string {
  return code.replace(/^\n+|\s+$/g, "");
}

/**
 * Make the editor read-only and as high as its code, without scrolling, with space for the
 * buttons below the code.
 */
function readOnly(element: MucadEditor) {
  const editor = element.editor;
  editor.updateOptions({
    readOnly: true,
    domReadOnly: true,
    // Underline errors also in the read-only code, like in the playground.
    renderValidationDecorations: "on",
    contextmenu: false,
    folding: false,
    lineNumbers: "off",
    renderLineHighlight: "none",
    scrollBeyondLastLine: false,
    overviewRulerLanes: 0,
    padding: { top: 8, bottom: BUTTON_HEIGHT + 2 * BUTTON_MARGIN },
    // Scrolling over the snippet scrolls the page.
    scrollbar: { vertical: "hidden", alwaysConsumeMouseWheel: false },
  });
  const fit = () => {
    element.style.height = `${editor.getContentHeight()}px`;
  };
  editor.onDidContentSizeChange(fit);
  fit();
}

defineElement("mucad-codesnippet", MucadCodeSnippet);

declare global {
  interface HTMLElementTagNameMap {
    "mucad-codesnippet": MucadCodeSnippet;
  }
}
