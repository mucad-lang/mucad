// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { MucadElement, defineElement } from "./element";

/** The styles in the shadow root. */
const STYLE = `
:host {
  display: block;
  overflow: auto;
  background: var(--primary);
  color: var(--brighter);
}

:host([hidden]) {
  display: none;
}

pre {
  margin: 0;
  padding: 0.3rem 0.5rem;
  font: 0.8rem monospace;
  white-space: pre-wrap;
}
`;

/**
 * `<mucad-console>`: the printed lines of a build, e.g. of `print`.
 *
 * ```ts
 * console.lines = result.output;
 * ```
 */
export class MucadConsole extends MucadElement {
  private output: string[] = [];
  private pre?: HTMLPreElement;

  protected create() {
    this.pre = document.createElement("pre");
    this.createShadow(STYLE).append(this.pre);
    this.render();
  }

  /** The shown lines. */
  get lines(): string[] {
    return this.output;
  }

  set lines(lines: string[]) {
    this.output = lines;
    this.render();
  }

  /** Whether there are no lines. */
  get empty(): boolean {
    return this.output.length === 0;
  }

  private render() {
    if (this.pre) this.pre.textContent = this.output.join("\n");
  }
}

defineElement("mucad-console", MucadConsole);

declare global {
  interface HTMLElementTagNameMap {
    "mucad-console": MucadConsole;
  }
}
