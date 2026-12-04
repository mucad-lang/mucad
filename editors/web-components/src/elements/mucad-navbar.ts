// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import logo from "../assets/logo.svg";
import type { Documents } from "../services/documents";
import type { ThemeChoice } from "../theme";
import { MucadElement, defineElement, dropdown } from "./element";
import "./mucad-button";
import "./navbar.css";

/** The navigation bar, the children of the app are moved into `.actions` and `.links`. */
const TEMPLATE = `
<header class="navbar">
  <a href="https://mucad.org" target="_blank" rel="noopener noreferrer" class="logo">
    <img alt="µcad" />
    <span class="version"></span>
  </a>
  <span class="actions"></span>
  <span class="status"></span>
  <span class="documents dropdown">
    <input
      class="document-name"
      aria-label="Document name"
      title="The name of the document, a new name of an example creates an own document"
      spellcheck="false"
      autocomplete="off"
    />
    <mucad-button class="document-list-button" title="Show the documents" aria-expanded="false">▾</mucad-button>
    <div class="document-list dropdown-panel" role="listbox" hidden></div>
  </span>
  <div class="menu">
    <span class="code-menu dropdown">
      <mucad-button class="code-button" title="Save, compile and format the code" aria-expanded="false">
        Code ▾
      </mucad-button>
      <div class="code-panel dropdown-panel" hidden>
        <mucad-button class="save" title="Save the code, format and compile it">
          Save <kbd class="shortcut-key">S</kbd>
        </mucad-button>
        <mucad-button class="compile">Compile <kbd class="shortcut-key">Enter</kbd></mucad-button>
        <label class="toggle" title="Compile after each change">
          <input type="checkbox" class="auto-update" checked />
          Auto-update
        </label>
        <mucad-button class="format">Format <kbd class="shortcut-key">F</kbd></mucad-button>
        <label class="toggle" title="Format the code, when it is saved">
          <input type="checkbox" class="auto-format" checked />
          Auto-format
        </label>
      </div>
    </span>
    <span class="view-menu dropdown">
      <mucad-button class="view-button" title="The theme of the colors" aria-expanded="false">
        View ▾
      </mucad-button>
      <div class="view-panel dropdown-panel" role="radiogroup" aria-label="Theme" hidden>
        <label class="toggle"><input type="radio" name="mucad-theme" value="system" />System</label>
        <label class="toggle"><input type="radio" name="mucad-theme" value="dark" checked />Dark</label>
        <label class="toggle"><input type="radio" name="mucad-theme" value="light" />Light</label>
      </div>
    </span>
    <nav class="links"></nav>
  </div>
  <mucad-button class="menu-button" title="Menu" aria-expanded="false">☰</mucad-button>
</header>
`;

/** The modifier of shortcuts: ⌘ on macOS, otherwise Ctrl. */
const MODIFIER = /macintosh|mac os x/i.test(navigator.userAgent) ? "⌘" : "Ctrl+";

/**
 * `<mucad-navbar>`: the navigation bar of an editor with the logo and the version, the menu Code
 * with Save, Compile, Auto-update, Format and Auto-format, the name field and the list of the
 * documents, the menu View with the theme, and the status, e.g. `3D model`. On phones, the
 * menus and links are a menu on the right.
 *
 * The children of the app with `slot="actions"`, e.g. a share menu, are behind the menu View,
 * the ones with `slot="links"` are on the right.
 *
 * Events:
 * - `save`, `compile`, `format` of the buttons,
 * - `auto-update` and `auto-format` when they are switched, see `autoUpdate` and `autoFormat`,
 * - `theme` when another theme is chosen, see `theme`,
 * - `open-document`, `delete-document` with the key of the document as `detail.key`,
 * - `rename-document` with the new name as `detail.name`, see `refresh()`.
 */
export class MucadNavbar extends MucadElement {
  private documentsService?: Documents;
  private element = <T extends Element>(selector: string) => this.querySelector(selector) as T;
  /** Show or hide the list of documents. */
  private showDocumentList = (_open: boolean) => {};
  /** Show or hide the menu of actions and links on phones. */
  private showMenu = (_open: boolean) => {};

  protected create() {
    const actions = [...this.querySelectorAll(':scope > [slot="actions"]')];
    const links = [...this.querySelectorAll(':scope > [slot="links"]')];
    this.innerHTML = TEMPLATE;
    this.element<HTMLImageElement>(".logo img").src = logo;
    this.element(".actions").append(...actions);
    this.element(".links").append(...links);
    for (const key of this.querySelectorAll(".shortcut-key")) {
      key.textContent = MODIFIER + key.textContent;
    }
    this.listen();
  }

  /** The documents, whose shown one, list and modified flags are shown. */
  set documents(documents: Documents) {
    this.documentsService = documents;
    documents.addEventListener("change", () => this.refresh());
    this.refresh();
  }

  /** The version of µcad, e.g. `0.6.3`. */
  set version(version: string) {
    this.element(".version").textContent = `v${version}`;
  }

  /** Whether to compile after each change. */
  get autoUpdate(): boolean {
    return this.element<HTMLInputElement>(".auto-update").checked;
  }

  set autoUpdate(autoUpdate: boolean) {
    this.element<HTMLInputElement>(".auto-update").checked = autoUpdate;
  }

  /** Whether to format the code, when it is saved. */
  get autoFormat(): boolean {
    return this.element<HTMLInputElement>(".auto-format").checked;
  }

  set autoFormat(autoFormat: boolean) {
    this.element<HTMLInputElement>(".auto-format").checked = autoFormat;
  }

  /** The chosen theme, e.g. `system`, see `chooseTheme`. */
  get theme(): ThemeChoice {
    return this.element<HTMLInputElement>(".view-panel input:checked").value as ThemeChoice;
  }

  set theme(choice: ThemeChoice) {
    for (const input of this.querySelectorAll<HTMLInputElement>(".view-panel input")) {
      input.checked = input.value === choice;
    }
  }

  /** Mark that the code has changed since it was compiled, e.g. without auto-update. */
  set compileModified(modified: boolean) {
    this.element(".compile").classList.toggle("btn-bright", modified);
    this.markCodeMenu();
  }

  /** Mark the menu Code, while one of its buttons is marked, e.g. Save after a change. */
  private markCodeMenu() {
    const marked = !!this.querySelector(".code-panel .btn-bright");
    this.element(".code-button").classList.toggle("btn-bright", marked);
  }

  /** Show the status, e.g. `3D model` or `Errors`. */
  setStatus(status: string, error: boolean) {
    const element = this.element(".status");
    element.textContent = status;
    element.classList.toggle("error", error);
  }

  /** Show the name and the modified flag of the shown document, and the list, if it is open. */
  refresh() {
    const documents = this.documentsService;
    const document = documents?.shownDocument;
    const name = this.element<HTMLInputElement>(".document-name");
    if (globalThis.document.activeElement !== name) name.value = document?.name ?? "";
    const modified = !!document && !!documents?.isModified(document);
    this.element(".save").classList.toggle("btn-bright", modified);
    this.markCodeMenu();
    this.element(".documents").classList.toggle("modified", modified);
    if (!this.element<HTMLElement>(".document-list").hidden) this.renderDocumentList();
  }

  private listen() {
    const name = this.element<HTMLInputElement>(".document-name");
    const listButton = this.element<HTMLElement>(".document-list-button");
    const list = this.element<HTMLElement>(".document-list");
    const menu = this.element<HTMLElement>(".menu");
    const menuButton = this.element<HTMLElement>(".menu-button");

    this.element(".save").addEventListener("click", () => this.emit("save"));
    this.element(".compile").addEventListener("click", () => this.emit("compile"));
    this.element(".format").addEventListener("click", () => this.emit("format"));
    this.element(".auto-update").addEventListener("change", () => this.emit("auto-update"));
    this.element(".auto-format").addEventListener("change", () => this.emit("auto-format"));
    this.element(".view-panel").addEventListener("change", () => this.emit("theme"));

    // The menus Code and View, which are hidden after an action, but not after a switch.
    for (const name of ["code", "view"]) {
      const panel = this.element<HTMLElement>(`.${name}-panel`);
      const show = dropdown(this.element(`.${name}-button`), panel);
      panel.addEventListener("click", (event) => {
        if ((event.target as Element).closest(".button")) show(false);
      });
    }

    // A new name is applied with Enter or by leaving the name field, Escape restores the name.
    name.addEventListener("change", () => this.emit("rename-document", { name: name.value }));
    name.addEventListener("keydown", (event) => {
      if (event.key === "Escape") name.value = this.documentsService?.shownDocument?.name ?? "";
      if (event.key === "Enter" || event.key === "Escape") name.blur();
    });
    name.addEventListener("blur", () => this.refresh());

    // The list of documents is rendered, when it is opened.
    this.showDocumentList = dropdown(listButton, list, (open) => {
      if (open) this.renderDocumentList();
      list.hidden = !open;
    });
    this.showMenu = dropdown(
      menuButton,
      menu,
      (open) => menu.classList.toggle("open", open),
      () => menu.classList.contains("open"),
    );
    // The menu is hidden after an action or link, but not after a switch or opening a menu.
    menu.addEventListener("click", (event) => {
      const target = event.target as Element;
      if (target.closest(".code-button, .view-button")) return;
      if (target.closest(".button, a")) this.showMenu(false);
    });
  }

  /** Show the documents in groups: own documents, shared code and examples. */
  private renderDocumentList() {
    const documents = this.documentsService;
    const list = this.element<HTMLElement>(".document-list");
    list.replaceChildren();
    if (!documents) return;
    const groups: [string, string[]][] = [
      ["Own documents", documents.keys("own")],
      ["Shared code", documents.keys("shared")],
      ["Examples", documents.keys("example")],
    ];
    for (const [title, keys] of groups) {
      if (!keys.length) continue;
      const heading = document.createElement("p");
      heading.className = "document-group";
      heading.textContent = title;
      list.append(heading);
      for (const key of keys) {
        const shown = documents.get(key);
        const row = document.createElement("div");
        row.className = "document-row";
        const button = document.createElement("mucad-button");
        button.setAttribute("role", "option");
        button.setAttribute("aria-selected", String(key === documents.shown));
        button.textContent = documents.isModified(shown) ? `${shown.name} ●` : shown.name;
        button.addEventListener("click", () => {
          this.showDocumentList(false);
          this.emit("open-document", { key });
        });
        row.append(button);
        if (shown.kind === "own") {
          const remove = document.createElement("mucad-button");
          remove.className = "document-delete";
          remove.title = `Delete ${shown.name}`;
          remove.textContent = "✕";
          remove.addEventListener("click", (event) => {
            // The list stays open, also when it is rendered again.
            event.stopPropagation();
            this.emit("delete-document", { key });
          });
          row.append(remove);
        }
        list.append(row);
      }
    }
  }
}

defineElement("mucad-navbar", MucadNavbar);

declare global {
  interface HTMLElementTagNameMap {
    "mucad-navbar": MucadNavbar;
  }
  interface HTMLElementEventMap {
    save: CustomEvent<undefined>;
    compile: CustomEvent<undefined>;
    format: CustomEvent<undefined>;
    "auto-update": CustomEvent<undefined>;
    "auto-format": CustomEvent<undefined>;
    theme: CustomEvent<undefined>;
    "open-document": CustomEvent<{ key: string }>;
    "rename-document": CustomEvent<{ name: string }>;
    "delete-document": CustomEvent<{ key: string }>;
  }
}
