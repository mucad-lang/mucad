// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Compiler } from "../compiler/types";
import { errorMessage } from "../compiler/types";
import type { Platform } from "../platform";
import { MucadElement, defineElement, dropdown } from "./element";
import "./mucad-button";
import "./mucad-qr-code";

/** The share menu, the children of the element are moved in front of its actions. */
const TEMPLATE = `
<mucad-button class="share-button" title="Export the model, or share the code as link or QR code">
  Share ▾
</mucad-button>
<div class="share-panel dropdown-panel" hidden>
  <mucad-button class="copy-link" title="Copy a link with the code to the clipboard">Copy link</mucad-button>
  <label class="toggle" title="Share the code without comments, e.g. if it is too long for a link">
    <input type="checkbox" class="strip-comments" />
    Strip comments
  </label>
  <p class="share-error" hidden></p>
</div>
`;

/** The setting, whether the code is shared without comments. */
const STRIP_COMMENTS = "stripComments";

/**
 * `<mucad-share-menu>`: a button with a menu, which shares the code as link or QR code, with
 * the children of the element in front, e.g. a `<mucad-export-button>`. The link and the QR
 * code are updated, when the menu is opened, and with `update()`, e.g. after an edit.
 *
 * The menu is in the light DOM, so that it is styled like the other buttons and dropdowns of
 * its page.
 *
 * ```ts
 * menu.compiler = compiler;
 * menu.platform = webPlatform;
 * menu.link = (strip) => compiler.encodeLink(code, {}, strip);
 * ```
 */
export class MucadShareMenu extends MucadElement {
  /** The link with the code, with `strip` without comments, which fails for too long code. */
  link?: (strip: boolean) => Promise<string>;

  private platformService?: Platform;
  private panel?: HTMLElement;
  private copyButton?: HTMLElement;
  private stripComments?: HTMLInputElement;
  private error?: HTMLElement;
  private qrCode = document.createElement("mucad-qr-code");
  /** The number of the latest update of the menu, earlier updates are not shown. */
  private updates = 0;

  protected create() {
    const children = [...this.childNodes];
    this.classList.add("dropdown");
    this.innerHTML = TEMPLATE;
    const element = <T extends Element>(selector: string) => this.querySelector(selector) as T;
    const panel = (this.panel = element<HTMLElement>(".share-panel"));
    panel.prepend(...children);
    panel.append(this.qrCode);
    this.copyButton = element(".copy-link");
    this.stripComments = element(".strip-comments");
    this.error = element(".share-error");
    this.restoreStripComments();

    dropdown(element(".share-button"), panel, (open) => {
      panel.hidden = !open;
      if (open) void this.refresh();
    });
    this.copyButton.addEventListener("click", () => void this.copyLink());
    this.stripComments.addEventListener("change", () => {
      this.platformService?.setSetting(STRIP_COMMENTS, String(this.stripComments?.checked));
      // The shown QR code is of the link with the new setting.
      void this.refresh();
    });
  }

  /** The compiler, which encodes the QR code. */
  set compiler(compiler: Compiler) {
    this.qrCode.compiler = compiler;
  }

  /** The platform, which copies the link and keeps the setting of stripping comments. */
  set platform(platform: Platform) {
    this.platformService = platform;
    this.restoreStripComments();
  }

  /** The name of the saved QR code without `-qr.png`, e.g. of the document. */
  set name(name: string) {
    this.qrCode.name = name;
  }

  /** Saves the QR code, by default with a download. */
  set save(save: (name: string, data: Blob) => Promise<void>) {
    this.qrCode.save = save;
  }

  /** Update the link and the QR code of an open menu, e.g. after the code changed. */
  update() {
    if (this.panel && !this.panel.hidden) void this.refresh();
  }

  /** Check the setting, whether the code is shared without comments. */
  private restoreStripComments() {
    if (this.stripComments && this.platformService) {
      this.stripComments.checked = this.platformService.setting(STRIP_COMMENTS) === "true";
    }
  }

  /**
   * Show the QR code of the link, or the error, e.g. of code, which is too long for a link.
   * Only the latest update is shown.
   */
  private async refresh() {
    const update = ++this.updates;
    this.showError();
    const shareable = await this.drawQrCode();
    if (update !== this.updates) return;
    for (const element of [this.copyButton, this.qrCode]) {
      if (element) element.hidden = !shareable;
    }
  }

  /** Draw the QR code of the link, returns if it is drawn. */
  private async drawQrCode(): Promise<boolean> {
    const link = await this.shareLink();
    if (link === undefined) return false;
    try {
      await this.qrCode.draw(link);
      return true;
    } catch (error) {
      this.showError(`Cannot create the QR code: ${errorMessage(error)}`);
      return false;
    }
  }

  /** The link to share the code, `undefined` after an error. */
  private async shareLink(): Promise<string | undefined> {
    try {
      if (!this.link) throw new Error("There is no code");
      return await this.link(this.stripComments?.checked ?? false);
    } catch (error) {
      this.showError(`Cannot share the code: ${errorMessage(error)}`);
      return undefined;
    }
  }

  /** Copy the link with the code to the clipboard. */
  private async copyLink() {
    const link = await this.shareLink();
    const button = this.copyButton;
    if (link === undefined || !button) return;
    try {
      if (!this.platformService) throw new Error("There is no clipboard");
      await this.platformService.copyText(link);
      button.textContent = "Copied";
      setTimeout(() => (button.textContent = "Copy link"), 1500);
    } catch (error) {
      this.showError(`Cannot copy the link: ${errorMessage(error)}`);
    }
  }

  /** Show an error, or no error. */
  private showError(error?: string) {
    if (!this.error) return;
    this.error.textContent = error ?? "";
    this.error.hidden = error === undefined;
  }
}

defineElement("mucad-share-menu", MucadShareMenu);

declare global {
  interface HTMLElementTagNameMap {
    "mucad-share-menu": MucadShareMenu;
  }
}
