// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The base and the helpers of the custom elements: their definition, creation, events, styles,
 * loading and dropdowns.
 */

import { theme } from "../generated/theme";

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

  /** The shadow root with the style sheet `style`. */
  protected createShadow(style: string): ShadowRoot {
    const shadow = this.attachShadow({ mode: "open" });
    const sheet = document.createElement("style");
    sheet.textContent = style;
    shadow.append(sheet);
    return shadow;
  }
}

/** Define the custom element `name`, unless it is defined, e.g. by another bundle of a page. */
export function defineElement(name: string, constructor: CustomElementConstructor) {
  if (!customElements.get(name)) customElements.define(name, constructor);
}

/**
 * A color of the µcad theme in CSS: its custom property, with the color of the theme as
 * fallback on pages without the theme, e.g. in the documentation.
 */
export function color(name: keyof typeof theme): string {
  return `var(--${name}, ${theme[name]})`;
}

/** The size and the font of a button, see {@link buttonStyle}. */
export interface ButtonSize {
  height: string;
  padding: string;
  font: string;
}

/** The size of the buttons of the widgets of a view, e.g. `Reset camera`. */
export const WIDGET_BUTTON: ButtonSize = { height: "2.2rem", padding: "0 0.6rem", font: "inherit" };

/**
 * The style of the buttons and links of `selector` in the signal color on the primary color,
 * e.g. `Reset camera`, all of the same height.
 */
export function buttonStyle(selector: string, { height, padding, font }: ButtonSize): string {
  return `
${selector} {
  box-sizing: border-box;
  display: inline-flex;
  align-items: center;
  justify-content: center;
  height: ${height};
  min-width: ${height};
  padding: ${padding};
  border: 1px solid ${color("signal")};
  border-radius: 4px;
  background: ${color("primary")};
  color: ${color("signal")};
  font: ${font};
  text-decoration: none;
  cursor: pointer;
}
`;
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
