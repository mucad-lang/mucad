// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

/** The helpers of the custom elements: their definition, shadow roots, styles and loading. */

import { theme } from "../generated/theme";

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

/** The shadow root of `element` with the style sheet `style`. */
export function shadowWithStyle(element: HTMLElement, style: string): ShadowRoot {
  const shadow = element.attachShadow({ mode: "open" });
  const sheet = document.createElement("style");
  sheet.textContent = style;
  shadow.append(sheet);
  return shadow;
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

/**
 * Wait until the next frame has been laid out, e.g. for the size of a shown element, which
 * resize observers get after the animation frame callbacks.
 */
export function nextFrame(): Promise<void> {
  return new Promise((resolve) => requestAnimationFrame(() => setTimeout(resolve)));
}
