// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { BuildResult, CompilerSession, ExportFormat } from "../compiler/types";
import { errorMessage } from "../compiler/types";

/** The caption, the description and the MIME type of the files of each export format. */
const FORMATS: Record<ExportFormat, { caption: string; title: string; type: string }> = {
  stl: { caption: "Export STL", title: "Export the 3D model as STL", type: "model/stl" },
  svg: { caption: "Export SVG", title: "Export the 2D model as SVG", type: "image/svg+xml" },
  zip: {
    caption: "Export ZIP",
    title: "Export a file for each export attribute in a ZIP file",
    type: "application/zip",
  },
};

/**
 * The export format of the model of a build: a ZIP file for multiple export attributes, e.g. of
 * a model with multiple parts, otherwise STL for a 3D model and SVG for a 2D model, `undefined`
 * without model.
 */
export function exportFormat(result: BuildResult): ExportFormat | undefined {
  if (result.exports > 1) return "zip";
  switch (result.geometry.kind) {
    case "3d":
      return "stl";
    case "2d":
      return "svg";
    case "none":
      return undefined;
  }
}

/** Save a file with a download, e.g. of a page. */
async function download(name: string, data: Blob) {
  const link = document.createElement("a");
  link.href = URL.createObjectURL(data);
  link.download = name;
  link.click();
  URL.revokeObjectURL(link.href);
}

/**
 * `<mucad-export-button>`: a button, which exports the model of the last build of a compiler
 * session in its format, see `exportFormat`, e.g. `Export STL`. It is disabled without model.
 *
 * The button is in the light DOM, so that it is styled like the other buttons of its page. The
 * content of the element follows the caption in the button, e.g. a shortcut key.
 *
 * Events: `export-error` with the message as `detail.message`, e.g. of a render error.
 *
 * ```ts
 * button.session = session;
 * button.name = "brick";
 * button.update(await session.build(code));
 * ```
 */
export class MucadExportButton extends HTMLElement {
  /** The session, whose model is exported. */
  session?: CompilerSession;
  /** The name of the exported file without extension, e.g. of the document. */
  name = "model";
  /** Saves an exported file, by default with a download. */
  save: (name: string, data: Blob) => Promise<void> = download;

  private button?: HTMLButtonElement;
  private caption?: HTMLSpanElement;
  private format?: ExportFormat;

  connectedCallback() {
    // The element is created once, also when it is moved.
    if (this.button) return;
    this.button = document.createElement("button");
    this.caption = document.createElement("span");
    this.button.append(this.caption, ...this.childNodes);
    this.button.addEventListener("click", () => void this.export());
    this.append(this.button);
    this.show();
  }

  /** Whether there is no model to export. */
  get disabled(): boolean {
    return !this.format;
  }

  /** Show the export format of the model of a build of the session. */
  update(result: BuildResult) {
    this.format = result.success ? exportFormat(result) : undefined;
    this.show();
  }

  /** Export the model and save it, errors are dispatched as `export-error`. */
  async export() {
    const format = this.format;
    if (!format || !this.session) return;
    try {
      const data = await this.session.export(format, this.name);
      const blob = new Blob([data as BlobPart], { type: FORMATS[format].type });
      await this.save(`${this.name}.${format}`, blob);
    } catch (error) {
      const message = `Cannot export the model: ${errorMessage(error)}`;
      this.dispatchEvent(new CustomEvent("export-error", { detail: { message } }));
    }
  }

  private show() {
    if (!this.button || !this.caption) return;
    const format = this.format && FORMATS[this.format];
    this.caption.textContent = format?.caption ?? "Export";
    this.button.title = format?.title ?? "There is no model to export";
    this.button.disabled = !format;
  }
}

if (!customElements.get("mucad-export-button")) {
  customElements.define("mucad-export-button", MucadExportButton);
}

declare global {
  interface HTMLElementTagNameMap {
    "mucad-export-button": MucadExportButton;
  }
}
