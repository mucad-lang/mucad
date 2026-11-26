// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { MucadElement, defineElement } from "./element";

/**
 * `<mucad-button>`: the button of the components, styled as `.button` by `buttons.css`, e.g.
 * `<mucad-button class="save">Save</mucad-button>`.
 *
 * It is a button for assistive technologies and the keyboard: it can be focused and is
 * clicked with Enter and Space. While it is `disabled`, it cannot be focused and is not
 * clicked.
 *
 * An own element instead of a customized `<button is="…">`, which WebKit does not support,
 * e.g. the web view of the desktop app on Linux and macOS.
 */
export class MucadButton extends MucadElement {
  static observedAttributes = ["disabled"];

  protected create() {
    this.classList.add("button");
    if (!this.hasAttribute("role")) this.setAttribute("role", "button");
    this.updateDisabled();
    this.addEventListener("keydown", (event) => {
      if (event.key !== "Enter" && event.key !== " ") return;
      event.preventDefault();
      this.click();
    });
    // A disabled button is not clicked, the listeners of the click are not called.
    this.addEventListener(
      "click",
      (event) => {
        if (this.disabled) event.stopImmediatePropagation();
      },
      { capture: true },
    );
  }

  attributeChangedCallback() {
    this.updateDisabled();
  }

  /** Whether the button cannot be clicked. */
  get disabled(): boolean {
    return this.hasAttribute("disabled");
  }

  set disabled(disabled: boolean) {
    this.toggleAttribute("disabled", disabled);
  }

  private updateDisabled() {
    this.tabIndex = this.disabled ? -1 : 0;
    this.setAttribute("aria-disabled", String(this.disabled));
  }
}

defineElement("mucad-button", MucadButton);

declare global {
  interface HTMLElementTagNameMap {
    "mucad-button": MucadButton;
  }
}
