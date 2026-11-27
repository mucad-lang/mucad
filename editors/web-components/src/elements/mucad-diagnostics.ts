// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { type Diagnostic, type Severity, errorDiagnostic } from "../compiler/types";
import { MucadElement, defineElement } from "./element";

/** The symbol and the name of each severity, e.g. for its tooltip. */
const SEVERITIES: Record<Severity, { symbol: string; name: string }> = {
  error: { symbol: "✖", name: "Error" },
  warning: { symbol: "▲", name: "Warning" },
  advice: { symbol: "●", name: "Advice" },
};

/** The styles in the shadow root, with the colors of the severities of the theme. */
const STYLE = `
:host {
  display: block;
  overflow: auto;
  background: var(--primary);
  color: var(--bright);
  font: 0.8rem system-ui, sans-serif;
}

:host([hidden]) {
  display: none;
}

table {
  width: 100%;
  border-collapse: collapse;
}

tr.link {
  cursor: pointer;
}

tr.link:hover,
tr.link:focus-visible {
  outline: none;
  background: color-mix(in srgb, var(--darker) 35%, transparent);
}

td {
  padding: 0.2rem 0.5rem;
  vertical-align: top;
  border-bottom: 1px solid color-mix(in srgb, var(--darker) 40%, transparent);
}

.symbol {
  width: 1rem;
  text-align: center;
}

.position {
  width: 1%;
  white-space: nowrap;
  font-family: monospace;
  color: var(--bright);
}

.message {
  white-space: pre-wrap;
  color: var(--brighter);
}

.error .symbol { color: var(--error); }
.warning .symbol { color: var(--warning); }
.advice .symbol { color: var(--advice); }
`;

/**
 * `<mucad-diagnostics>`: the errors, warnings and advices of a build as table, each with a
 * symbol and a color of its severity, its position in the code as `line:column` and its
 * message. Errors without position are added with `addError`, e.g. of saving a file.
 *
 * Events: `select-diagnostic` with the diagnostic as `detail`, when an entry with a position is
 * clicked or activated with Enter, e.g. to select its code in the editor.
 *
 * ```ts
 * diagnostics.diagnostics = result.diagnostics;
 * ```
 */
export class MucadDiagnostics extends MucadElement {
  private items: Diagnostic[] = [];
  private body?: HTMLTableSectionElement;

  protected create() {
    const table = document.createElement("table");
    this.body = table.createTBody();
    this.createShadow(STYLE).append(table);
    this.render();
  }

  /** The shown diagnostics. */
  get diagnostics(): Diagnostic[] {
    return this.items;
  }

  set diagnostics(diagnostics: Diagnostic[]) {
    this.items = diagnostics;
    this.render();
  }

  /** Add an error without position in front of the diagnostics, e.g. of saving a file. */
  addError(message: string) {
    this.diagnostics = [errorDiagnostic(message), ...this.items];
  }

  /** Whether there are no diagnostics. */
  get empty(): boolean {
    return this.items.length === 0;
  }

  private render() {
    this.body?.replaceChildren(...this.items.map((diagnostic) => this.row(diagnostic)));
  }

  /** The row of a diagnostic, which selects it, if it has a position. */
  private row(diagnostic: Diagnostic): HTMLTableRowElement {
    const element = row(diagnostic);
    if (diagnostic.startLineNo > 0) {
      element.className += " link";
      element.tabIndex = 0;
      element.title = "Show in the code";
      element.addEventListener("click", () => this.emit("select-diagnostic", diagnostic));
      element.addEventListener("keydown", (event) => {
        if (event.key === "Enter") this.emit("select-diagnostic", diagnostic);
      });
    }
    return element;
  }
}

/** The row of a diagnostic. */
function row(diagnostic: Diagnostic): HTMLTableRowElement {
  const { symbol, name } = SEVERITIES[diagnostic.severity];
  const row = document.createElement("tr");
  row.className = diagnostic.severity;
  const cell = (className: string, text: string) => {
    const cell = row.insertCell();
    cell.className = className;
    cell.textContent = text;
    return cell;
  };
  cell("symbol", symbol).title = name;
  const { startLineNo: line, startColumn: column } = diagnostic;
  cell("position", line > 0 ? `${line}:${column}` : "");
  cell("message", diagnostic.message);
  return row;
}

defineElement("mucad-diagnostics", MucadDiagnostics);

declare global {
  interface HTMLElementTagNameMap {
    "mucad-diagnostics": MucadDiagnostics;
  }
  interface HTMLElementEventMap {
    "select-diagnostic": CustomEvent<Diagnostic>;
  }
}
