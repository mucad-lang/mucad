// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Compiler } from "../compiler/types";
import { errorMessage } from "../compiler/types";
import { wasmCompiler } from "../compiler/wasm";
import { theme } from "../generated/theme";
import type { MucadEditor } from "./mucad-editor";
import type { MucadExportButton } from "./mucad-export-button";
import type { MucadViewer } from "./mucad-viewer";
import "./mucad-editor";
import "./mucad-export-button";
import "./mucad-viewer";

/**
 * The styles in the shadow root: the code on the left side, its model on the right side and
 * its log below both, with the colors of the µcad theme, also on pages without them.
 */
const STYLE = `
:host {
  display: grid;
  grid-template-columns: minmax(0, 1fr) minmax(0, 1fr);
  margin: 1rem 0;
  border: 1px solid var(--darker, ${theme.darker});
  background: var(--primary, ${theme.primary});
}

::slotted(*) {
  display: block;
}

.code {
  position: relative;
  min-width: 0;
}

/* The code takes the whole width, if there is no model. */
:host(:not([model])) .code {
  grid-column: 1 / -1;
}

/* The export and the link to the playground at the top right of the code. */
.actions {
  position: absolute;
  top: 6px;
  right: 6px;
  z-index: 1;
  display: flex;
  gap: 6px;
}

/* The buttons in pixels like the code. */
.play,
.actions button {
  padding: 2px 8px;
  border: 1px solid var(--signal, ${theme.signal});
  border-radius: 4px;
  background: var(--primary, ${theme.primary});
  color: var(--signal, ${theme.signal});
  font: 13px system-ui, sans-serif;
  text-decoration: none;
  cursor: pointer;
}

.play:hover,
.actions button:hover {
  background: var(--signal, ${theme.signal});
  color: var(--primary, ${theme.primary});
}

mucad-viewer {
  border-left: 1px solid var(--darker, ${theme.darker});
}

.log {
  grid-column: 1 / -1;
  margin: 0;
  padding: 0.5rem;
  border-top: 1px solid var(--darker, ${theme.darker});
  overflow-x: auto;
  color: var(--bright, ${theme.bright});
  font: 0.8rem monospace;
  white-space: pre-wrap;
}

.log.error {
  color: var(--complementary, ${theme.complementary});
}

[hidden] {
  display: none;
}
`;

/**
 * `<mucad-codesnippet>`: µcad code in a read-only editor, e.g. in the documentation, with the
 * model of the code in a viewer on the right side, if it has a model, and the errors and
 * warnings of the code in a log below.
 *
 * The code is the text content of the element. It is compiled, when the snippet becomes
 * visible, all snippets and viewers of a page share one compiler. At the top right of the code,
 * a button exports its model, if it has one, and a link opens it in the playground, if the
 * code is not too long for a link.
 *
 * ```html
 * <mucad-codesnippet>std::geo2d::Circle(r = 10mm);</mucad-codesnippet>
 * ```
 *
 * The attribute `model` is set, while the snippet shows a model. The attribute `name` is the
 * name of the exported files, by default `model`.
 */
export class MucadCodeSnippet extends HTMLElement {
  /** The compiler, by default the one in WebAssembly. */
  compiler?: Compiler;

  private code = "";
  private editor?: MucadEditor;
  private viewer?: MucadViewer;
  private log?: HTMLPreElement;
  private play?: HTMLAnchorElement;
  private exportButton?: MucadExportButton;
  private observer?: IntersectionObserver;
  /** Whether the code has been compiled, e.g. after the snippet became visible. */
  private loaded = false;

  connectedCallback() {
    // The element is created once, also when it is moved.
    if (!this.editor) this.create();
    if (!this.loaded) this.loadWhenVisible();
  }

  disconnectedCallback() {
    this.observer?.disconnect();
    this.observer = undefined;
  }

  /**
   * Replace the code by the editor with the export and the link to the playground, and the
   * log, the viewer is added for a model.
   */
  private create() {
    // The code without the line breaks around it, e.g. of a code block.
    this.code = (this.textContent ?? "").replace(/^\n+|\s+$/g, "");
    this.textContent = "";

    const shadow = this.attachShadow({ mode: "open" });
    const style = document.createElement("style");
    style.textContent = STYLE;
    const code = document.createElement("div");
    code.className = "code";
    const slot = document.createElement("slot");
    slot.name = "editor";
    this.play = document.createElement("a");
    this.play.className = "play";
    this.play.textContent = "Edit";
    this.play.title = "Edit the code in the playground";
    this.play.target = "_blank";
    this.play.rel = "noopener";
    this.play.hidden = true;
    this.exportButton = document.createElement("mucad-export-button");
    this.exportButton.name = this.getAttribute("name") ?? "model";
    this.exportButton.hidden = true;
    this.exportButton.addEventListener("export-error", (event) => {
      this.showLog((event as CustomEvent<{ message: string }>).detail.message, true);
    });
    const actions = document.createElement("div");
    actions.className = "actions";
    actions.append(this.exportButton, this.play);
    code.append(slot, actions);
    this.log = document.createElement("pre");
    this.log.className = "log";
    this.log.hidden = true;
    shadow.append(style, code, this.log);

    // The editor is in the light DOM, because Monaco adds its styles to the document.
    const editor = (this.editor = document.createElement("mucad-editor"));
    editor.slot = "editor";
    this.append(editor);
    readOnly(editor);
    editor.value = this.code;
  }

  /** Compile the code, when the snippet becomes visible, e.g. when it is scrolled to. */
  private loadWhenVisible() {
    this.observer?.disconnect();
    this.observer = new IntersectionObserver((entries) => {
      if (!entries.some((entry) => entry.isIntersecting)) return;
      this.observer?.disconnect();
      this.observer = undefined;
      void this.load();
    });
    this.observer.observe(this);
  }

  /** Compile the code and show its model, if there is one, and its diagnostics. */
  private async load() {
    this.loaded = true;
    try {
      const compiler = (this.compiler ??= await wasmCompiler());
      void this.linkPlayground(compiler);
      // The session keeps the model to export it.
      const session = compiler.session();
      const result = await session.build(this.code);
      if (!result) return;
      this.editor?.setDiagnostics(result.diagnostics);
      if (this.exportButton) {
        this.exportButton.session = session;
        this.exportButton.update(result);
        this.exportButton.hidden = this.exportButton.disabled;
      }
      if (result.geometry.kind === "none") {
        this.removeViewer();
      } else {
        // The camera is fitted to the size of the viewer, after it is laid out.
        const viewer = this.addViewer();
        await nextFrame();
        viewer.show(result.geometry);
      }
      this.showLog(result.report, !result.success);
    } catch (error) {
      this.removeViewer();
      this.showLog(errorMessage(error), true);
    }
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
   * The viewer of the model, which is only created for a model, because each viewer has a
   * WebGL context, whose number is limited.
   */
  private addViewer(): MucadViewer {
    if (!this.viewer) {
      this.viewer = document.createElement("mucad-viewer");
      this.log?.before(this.viewer);
      this.setAttribute("model", "");
    }
    return this.viewer;
  }

  private removeViewer() {
    this.viewer?.remove();
    this.viewer = undefined;
    this.removeAttribute("model");
  }

  /** Show the log, if there is a `report`, as error, if `error`. */
  private showLog(report: string, error: boolean) {
    if (!this.log) return;
    this.log.textContent = report.trim();
    this.log.classList.toggle("error", error);
    this.log.hidden = !this.log.textContent;
  }
}

/**
 * Wait until the next frame has been laid out, e.g. for the size of a shown element, which
 * resize observers get after the animation frame callbacks.
 */
function nextFrame(): Promise<void> {
  return new Promise((resolve) => requestAnimationFrame(() => setTimeout(resolve)));
}

/** Make the editor read-only and as high as its code, without scrolling. */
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
    padding: { top: 8, bottom: 8 },
    // Scrolling over the snippet scrolls the page.
    scrollbar: { vertical: "hidden", alwaysConsumeMouseWheel: false },
  });
  const fit = () => {
    element.style.height = `${editor.getContentHeight()}px`;
  };
  editor.onDidContentSizeChange(fit);
  fit();
}

if (!customElements.get("mucad-codesnippet")) {
  customElements.define("mucad-codesnippet", MucadCodeSnippet);
}

declare global {
  interface HTMLElementTagNameMap {
    "mucad-codesnippet": MucadCodeSnippet;
  }
}
