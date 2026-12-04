// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { EditorSearch, type SearchQuery } from "../search";
import { MucadElement, defineElement } from "./element";
import type { MucadEditor } from "./mucad-editor";

/** The bar: the search in one row, the replacement in a second row, which can be shown. */
const TEMPLATE = `
<div class="row">
  <button id="mode" class="icon" title="Toggle Replace (Ctrl+H)" aria-expanded="false">›</button>
  <div class="field">
    <input id="find" placeholder="Find" spellcheck="false" aria-label="Find">
    <button id="case" class="switch" title="Match Case (Alt+C)">Aa</button>
    <button id="word" class="switch" title="Match Whole Word (Alt+W)"><u>ab</u></button>
    <button id="regex" class="switch" title="Use Regular Expression (Alt+R)">.*</button>
  </div>
  <span id="count" aria-live="polite"></span>
  <button id="previous" class="icon" title="Previous Match (Shift+Enter)">↑</button>
  <button id="next" class="icon" title="Next Match (Enter)">↓</button>
  <button id="close" class="icon" title="Close (Escape)">✕</button>
</div>
<div id="replace-row" class="row" hidden>
  <span class="indent"></span>
  <div class="field">
    <input id="replace" placeholder="Replace" spellcheck="false" aria-label="Replace">
  </div>
  <button id="replace-one" title="Replace (Enter)">Replace</button>
  <button id="replace-all" title="Replace All (Ctrl+Alt+Enter)">All</button>
</div>
`;

/** The styles in the shadow root. */
const STYLE = `
:host {
  display: block;
  padding: 0.3rem 0.5rem;
  background: var(--primary);
  border-bottom: 1px solid var(--darker);
  color: var(--brighter);
  font: 0.85rem sans-serif;
  --button-height: 1.7rem;
  --button-padding: 0 0.5rem;
}

:host([hidden]),
[hidden] {
  display: none !important;
}

.row {
  display: flex;
  align-items: center;
  gap: 0.3rem;
}

.row + .row {
  margin-top: 0.3rem;
}

.field {
  display: flex;
  flex: 1;
  min-width: 6rem;
  max-width: 24rem;
  height: var(--button-height);
  align-items: center;
  border: 1px solid var(--darker);
  border-radius: 4px;
}

.field:focus-within {
  border-color: var(--signal);
}

.field.error {
  border-color: var(--error);
}

input {
  flex: 1;
  min-width: 0;
  height: 100%;
  padding: 0 0.4rem;
  border: none;
  outline: none;
  background: transparent;
  color: inherit;
  font: 0.85rem monospace;
}

.icon,
.switch {
  justify-content: center;
  min-width: var(--button-height);
  padding: 0;
  border-color: transparent;
  background: transparent;
  color: var(--bright);
}

.switch {
  height: calc(var(--button-height) - 6px);
  min-width: calc(var(--button-height) - 2px);
  margin-right: 2px;
  font: 0.8rem monospace;
}

.icon:hover:not(:disabled),
.switch:hover {
  color: var(--signal);
}

.switch[aria-pressed="true"] {
  border-color: var(--signal);
  color: var(--signal);
}

#mode {
  transition: transform 0.1s;
}

#mode[aria-expanded="true"] {
  transform: rotate(90deg);
}

.indent {
  width: var(--button-height);
  flex: none;
}

#count {
  min-width: 5.5rem;
  white-space: nowrap;
  color: var(--bright);
}

#count.none {
  color: var(--error);
}
`;

/**
 * `<mucad-search-bar>`: the search in the code of a `<mucad-editor>`, with a mode to replace the
 * matches, and switches to match the case, whole words or a regular expression.
 *
 * ```ts
 * bar.editor = editor;
 * bar.toggle(); // e.g. with Ctrl+F
 * bar.toggle(true); // with replacing, e.g. with Ctrl+H
 * ```
 *
 * In the bar, Enter selects the next match, Shift+Enter the previous one, Escape closes it.
 * In the replacement, Enter replaces the current match, Ctrl+Alt+Enter all of them. The matches
 * are highlighted in the code, while the bar is open.
 */
export class MucadSearchBar extends MucadElement {
  /** The editor, whose code is searched. */
  editor?: MucadEditor;

  private search?: EditorSearch;
  private shadow?: ShadowRoot;

  protected create() {
    this.hidden = true;
    this.shadow = this.createShadow(STYLE);
    this.shadow.innerHTML = TEMPLATE;
    const find = this.input("find");
    const replace = this.input("replace");

    find.addEventListener("input", () => this.searchQuery());
    for (const id of ["case", "word", "regex"]) {
      this.button(id).setAttribute("aria-pressed", "false");
      this.button(id).addEventListener("click", () => this.toggleSwitch(id));
    }
    this.button("mode").addEventListener("click", () => this.setReplacing(!this.replacing));
    this.button("previous").addEventListener("click", () => this.search?.previous());
    this.button("next").addEventListener("click", () => this.search?.next());
    this.button("close").addEventListener("click", () => this.close());
    this.button("replace-one").addEventListener("click", () => this.search?.replace(replace.value));
    this.button("replace-all").addEventListener("click", () =>
      this.search?.replaceAll(replace.value),
    );

    this.shadow.addEventListener("keydown", (event) => this.onKeyDown(event as KeyboardEvent));
  }

  /** Whether the bar is open. */
  get isOpen(): boolean {
    return !this.hidden;
  }

  /** Whether the replacement is shown. */
  get replacing(): boolean {
    return !this.element("replace-row").hidden;
  }

  /**
   * Open the bar, with the replacement with `replace`, and focus it. When it opens, a selected
   * text in one line becomes the searched text, not when it is open, e.g. when its mode changes,
   * where the selection is the current match.
   */
  open(replace = false) {
    const codeEditor = this.editor?.editor;
    if (!codeEditor || !this.shadow) return;
    const find = this.input("find");
    if (!this.search) {
      const selection = codeEditor.getSelection();
      const model = codeEditor.getModel();
      if (
        selection &&
        model &&
        !selection.isEmpty() &&
        selection.startLineNumber === selection.endLineNumber
      ) {
        find.value = model.getValueInRange(selection);
      }
      this.search = new EditorSearch(codeEditor, () => this.render());
      this.searchQuery();
    }
    this.hidden = false;
    this.setReplacing(replace);
    const focused = replace && find.value ? this.input("replace") : find;
    focused.focus();
    focused.select();
  }

  /** Close the bar, remove the highlights and focus the code. */
  close() {
    if (this.hidden) return;
    this.hidden = true;
    this.search?.dispose();
    this.search = undefined;
    this.editor?.editor.focus();
  }

  /**
   * Open the bar, with the replacement with `replace`, or close it, if it is open in this mode,
   * e.g. with Ctrl+F or Ctrl+H. In the other mode, it changes the mode.
   */
  toggle(replace = false) {
    if (this.isOpen && this.replacing === replace) this.close();
    else this.open(replace);
  }

  /** Show or hide the replacement. */
  private setReplacing(replace: boolean) {
    this.element("replace-row").hidden = !replace;
    this.button("mode").setAttribute("aria-expanded", String(replace));
  }

  /** The query of the input and the switches. */
  private query(): SearchQuery {
    const pressed = (id: string) => this.button(id).getAttribute("aria-pressed") === "true";
    return {
      text: this.input("find").value,
      matchCase: pressed("case"),
      wholeWord: pressed("word"),
      regex: pressed("regex"),
    };
  }

  /** Search for the query, e.g. after it changed. */
  private searchQuery() {
    this.search?.search(this.query());
  }

  /** Switch the switch `id` on or off, e.g. `case`, and search again. */
  private toggleSwitch(id: string) {
    const button = this.button(id);
    button.setAttribute("aria-pressed", String(button.getAttribute("aria-pressed") !== "true"));
    this.searchQuery();
  }

  /** Show the number of the matches, the current one and an invalid regular expression. */
  private render() {
    const search = this.search;
    if (!search || !this.shadow) return;
    const count = this.element("count");
    const text = this.input("find").value;
    const current = search.current;
    count.textContent = !text
      ? ""
      : search.error
        ? "Invalid"
        : search.count === 0
          ? "No results"
          : current < 0
            ? `${search.count} results`
            : `${current + 1} of ${search.count}`;
    count.classList.toggle("none", !!text && (search.count === 0 || !!search.error));
    count.title = search.error ?? "";
    this.input("find").parentElement?.classList.toggle("error", !!search.error);
    for (const id of ["previous", "next", "replace-one", "replace-all"]) {
      this.button(id).disabled = search.count === 0;
    }
  }

  private onKeyDown(event: KeyboardEvent) {
    const target = event.target as HTMLElement;
    const ctrl = event.ctrlKey || event.metaKey;
    const switches: Record<string, string> = { c: "case", w: "word", r: "regex" };
    if (event.key === "Escape") {
      this.close();
    } else if (event.altKey && !ctrl && switches[event.key.toLowerCase()]) {
      this.toggleSwitch(switches[event.key.toLowerCase()]!);
    } else if (event.key === "Enter" && target.id === "find") {
      if (event.shiftKey) this.search?.previous();
      else this.search?.next();
    } else if (event.key === "Enter" && target.id === "replace") {
      const replacement = this.input("replace").value;
      if (ctrl && event.altKey) this.search?.replaceAll(replacement);
      else this.search?.replace(replacement);
    } else {
      return;
    }
    event.preventDefault();
    event.stopPropagation();
  }

  private element(id: string): HTMLElement {
    return this.shadow!.getElementById(id)!;
  }

  private input(id: string): HTMLInputElement {
    return this.element(id) as HTMLInputElement;
  }

  private button(id: string): HTMLButtonElement {
    return this.element(id) as HTMLButtonElement;
  }
}

defineElement("mucad-search-bar", MucadSearchBar);

declare global {
  interface HTMLElementTagNameMap {
    "mucad-search-bar": MucadSearchBar;
  }
}
