// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The base and the helpers of the custom elements: their definition, creation, events, styles,
 * loading and dropdowns.
 */

import BUTTONS_CSS from "../buttons.css?inline";
import { theme } from "../generated/theme";

/** The style sheets of the shadow roots by their CSS, which their elements share. */
const styleSheets = new Map<string, CSSStyleSheet>();

/** The style sheet of `css`, which the shadow roots of the elements share. */
function styleSheet(css: string): CSSStyleSheet {
  let sheet = styleSheets.get(css);
  if (!sheet) {
    sheet = new CSSStyleSheet();
    sheet.replaceSync(css);
    styleSheets.set(css, sheet);
  }
  return sheet;
}

/**
 * The colors of the µcad theme as custom properties of each element, e.g. `--signal`, also on
 * pages without the theme, e.g. in the documentation.
 */
const THEME_CSS = `:host {
${Object.entries(theme)
  .map(([name, color]) => `  --${name}: ${color};`)
  .join("\n")}
}`;

/** The detail of the event `type`, which is declared in `HTMLElementEventMap`. */
type EventDetail<K extends keyof HTMLElementEventMap> =
  HTMLElementEventMap[K] extends CustomEvent<infer T> ? T : never;

/**
 * The base of the µcad elements, which are created once, when they are connected the first
 * time, also when they are moved later, e.g. into a panel of a dock.
 *
 * Their events are declared in `HTMLElementEventMap` as `CustomEvent`, so that their listeners
 * get their typed `detail`, e.g. `event.detail.code` of `code-change`.
 */
export abstract class MucadElement extends HTMLElement {
  private created = false;

  connectedCallback() {
    if (!this.created) {
      this.created = true;
      this.create();
    }
    this.connected();
  }

  /** Create the content of the element, once. */
  protected abstract create(): void;

  /** Called, whenever the element is connected, after it has been created. */
  protected connected() {}

  /** Dispatch the event `type` with its `detail`. */
  protected emit<K extends keyof HTMLElementEventMap>(
    type: K,
    ...[detail]: EventDetail<K> extends undefined ? [] : [EventDetail<K>]
  ) {
    this.dispatchEvent(new CustomEvent(type, { detail }));
  }

  /**
   * The shadow root with the colors of the µcad theme, e.g. `var(--signal)`, the buttons of
   * `buttons.css` and the style sheet `style`.
   */
  protected createShadow(style: string): ShadowRoot {
    const shadow = this.attachShadow({ mode: "open" });
    shadow.adoptedStyleSheets = [THEME_CSS, BUTTONS_CSS, style].map(styleSheet);
    return shadow;
  }
}

/** Define the custom element `name`, unless it is defined, e.g. by another bundle of a page. */
export function defineElement(name: string, constructor: CustomElementConstructor) {
  if (!customElements.get(name)) customElements.define(name, constructor);
}

/**
 * Call `callback` once, when `element` becomes visible, e.g. when it is scrolled to, to load
 * its content only then. The returned function cancels it, e.g. when the element is removed.
 */
export function whenVisible(element: Element, callback: () => void): () => void {
  const observer = new IntersectionObserver((entries) => {
    if (!entries.some((entry) => entry.isIntersecting)) return;
    observer.disconnect();
    callback();
  });
  observer.observe(element);
  return () => observer.disconnect();
}

/** The text of the file `src`, e.g. µcad code, relative to the page. */
export async function fetchText(src: string): Promise<string> {
  const response = await fetch(src);
  if (!response.ok) throw new Error(`Cannot load ${src}: ${response.status}`);
  return response.text();
}

/**
 * Wait until the next frame has been laid out, e.g. for the size of a shown element, which
 * resize observers get after the animation frame callbacks.
 */
export function nextFrame(): Promise<void> {
  return new Promise((resolve) => requestAnimationFrame(() => setTimeout(resolve)));
}

/**
 * A dropdown: `button` opens and closes `panel`, a click outside of both closes it.
 *
 * `show` shows or hides the panel, by default with `hidden`, e.g. also to update it, when it is
 * opened, `isOpen` tells whether it is shown. The state is also the `aria-expanded` of the
 * button. Returns the function, which opens or closes the panel, e.g. after a choice in it.
 */
export function dropdown(
  button: HTMLElement,
  panel: HTMLElement,
  show: (open: boolean) => void = (open) => (panel.hidden = !open),
  isOpen: () => boolean = () => !panel.hidden,
): (open: boolean) => void {
  const setOpen = (open: boolean) => {
    show(open);
    button.setAttribute("aria-expanded", String(open));
  };
  button.addEventListener("click", () => setOpen(!isOpen()));
  document.addEventListener("click", (event) => {
    const target = event.target as Node;
    if (isOpen() && !panel.contains(target) && !button.contains(target)) setOpen(false);
  });
  return setOpen;
}
