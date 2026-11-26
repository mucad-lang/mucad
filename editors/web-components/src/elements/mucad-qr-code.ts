// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Compiler } from "../compiler/types";
import { download } from "../platform";
import { MucadElement, defineElement } from "./element";
import "./mucad-button";

/** The number of modules of the quiet zone around a QR code. */
const QR_QUIET_ZONE = 4;

/**
 * Draw the modules of a QR code (row by row, 1 for dark) on `canvas`, dark on white with a quiet
 * zone, with at least 512 pixels for a sharp image.
 */
export function drawQrCode(canvas: HTMLCanvasElement, modules: Uint8Array) {
  const width = Math.sqrt(modules.length);
  const size = width + 2 * QR_QUIET_ZONE;
  const scale = Math.max(2, Math.ceil(512 / size));
  canvas.width = canvas.height = size * scale;
  const context = canvas.getContext("2d")!;
  context.fillStyle = "#ffffff";
  context.fillRect(0, 0, canvas.width, canvas.height);
  context.fillStyle = "#000000";
  modules.forEach((dark, index) => {
    if (!dark) return;
    const x = (index % width) + QR_QUIET_ZONE;
    const y = Math.floor(index / width) + QR_QUIET_ZONE;
    context.fillRect(x * scale, y * scale, scale, scale);
  });
}

/**
 * `<mucad-qr-code>`: the QR code of a text, e.g. of a shared link, with a button, which saves
 * it as PNG.
 *
 * The QR code is in the light DOM, so that it is styled like the other buttons of its page.
 *
 * ```ts
 * qrCode.compiler = compiler;
 * await qrCode.draw("https://play.mucad.org/#wrUBQUQABENpcmNsZShyID0gMTBtbSk7CgM");
 * ```
 */
export class MucadQrCode extends MucadElement {
  /** The compiler, which encodes the QR code. */
  compiler?: Compiler;
  /** The name of the saved file without `-qr.png`, e.g. of the document. */
  name = "model";
  /** Saves the PNG file, by default with a download. */
  save: (name: string, data: Blob) => Promise<void> = download;

  private canvas?: HTMLCanvasElement;
  /** The number of the latest drawing, earlier ones are not drawn. */
  private drawings = 0;

  protected create() {
    this.canvas = document.createElement("canvas");
    const button = document.createElement("mucad-button");
    button.textContent = "Download QR code as PNG";
    button.addEventListener("click", () => this.saveImage());
    this.append(this.canvas, button);
  }

  /**
   * Draw the QR code of `text`, unless another one is drawn meanwhile. Fails, e.g. for a text,
   * which is too long for a QR code.
   */
  async draw(text: string) {
    const drawing = ++this.drawings;
    if (!this.compiler) throw new Error("<mucad-qr-code> has no compiler");
    const modules = await this.compiler.qrCode(text);
    if (drawing === this.drawings && this.canvas) drawQrCode(this.canvas, modules);
  }

  /** Save the QR code as PNG. */
  private saveImage() {
    this.canvas?.toBlob((blob) => {
      if (blob) void this.save(`${this.name}-qr.png`, blob);
    }, "image/png");
  }
}

defineElement("mucad-qr-code", MucadQrCode);

declare global {
  interface HTMLElementTagNameMap {
    "mucad-qr-code": MucadQrCode;
  }
}
