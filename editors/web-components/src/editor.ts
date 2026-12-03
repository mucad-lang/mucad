// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import * as monaco from "monaco-editor/editor/editor.api";
import EditorWorker from "monaco-editor/editor/editor.worker?worker";
// The API contains no features of the editor, e.g. the suggestions of completions.
import "monaco-editor/editor/contrib/suggest/browser/suggestController";
import type {
  Completion,
  Diagnostic,
  LiteralRange,
  Severity,
  SteppedLiteral,
} from "./compiler/types";
import { type ThemeColors, type ThemeName, themes } from "./generated/theme";
import { onThemeChange, themeName } from "./theme";
import "./editor.css";

/** A Monaco editor of µcad code. */
export type CodeEditor = monaco.editor.IStandaloneCodeEditor;

self.MonacoEnvironment = { getWorker: () => new EditorWorker() };

const LANGUAGE = "mucad";

/** The keywords of µcad. */
const KEYWORDS = [
  "as", "assembly", "const", "else", "enum", "extern", "fn", "if", "init", "match",
  "material", "mod", "op", "part", "prop", "pub", "return", "sketch", "struct", "super",
  "type", "unit", "use",
];

/** The built-in types of µcad. */
const TYPES = [
  "Integer", "Scalar", "String", "Color", "Length", "Area", "Volume", "Angle", "Weight",
  "Density", "Bool",
];

/** Register the µcad language with keywords, types, units and comments. */
function registerLanguage() {
  monaco.languages.register({ id: LANGUAGE, extensions: [".mu"] });
  monaco.languages.setMonarchTokensProvider(LANGUAGE, {
    keywords: KEYWORDS,
    types: TYPES,
    tokenizer: {
      root: [
        [/\/\/.*$/, "comment"],
        [/\/\*/, "comment", "@comment"],
        [/"([^"\\]|\\.)*"/, "string"],
        [/#\[[^\]]*\]/, "annotation"],
        [/@\w+/, "annotation"],
        [/\d+(\.\d+)?(%|[a-zA-Zµ°²³]+)?/, "number"],
        [/\b(true|false)\b/, "number"],
        [/[a-zA-Z_]\w*/, { cases: { "@keywords": "keyword", "@types": "type", "@default": "identifier" } }],
      ],
      comment: [
        [/\*\//, "comment", "@pop"],
        [/./, "comment"],
      ],
    },
  });
  monaco.languages.setLanguageConfiguration(LANGUAGE, {
    comments: { lineComment: "//", blockComment: ["/*", "*/"] },
    brackets: [["{", "}"], ["[", "]"], ["(", ")"]],
    autoClosingPairs: [
      { open: "{", close: "}" },
      { open: "[", close: "]" },
      { open: "(", close: ")" },
      { open: '"', close: '"' },
    ],
  });
}

/** The Monaco theme of the µcad theme `name`, e.g. `mucad-light`. */
const monacoTheme = (name: ThemeName) => `${LANGUAGE}-${name}`;

/**
 * Define the Monaco themes of the µcad themes, and switch the editors with the theme of the
 * page.
 */
function defineThemes() {
  const color = (hex: string) => hex.slice(1);
  for (const [name, theme] of Object.entries(themes) as [ThemeName, ThemeColors][]) {
    monaco.editor.defineTheme(monacoTheme(name), {
      base: name === "light" ? "vs" : "vs-dark",
      inherit: true,
      rules: [
        { token: "keyword", foreground: color(theme.guide), fontStyle: "bold" },
        { token: "type", foreground: color(theme.signal) },
        { token: "number", foreground: color(theme.signal) },
        { token: "string", foreground: color(theme.bright) },
        { token: "comment", foreground: color(theme.darker), fontStyle: "italic" },
        { token: "annotation", foreground: color(theme.bright) },
        { token: "identifier", foreground: color(theme.brighter) },
      ],
      colors: {
        "editor.background": theme.primary,
        "editor.foreground": theme.brighter,
        "editorLineNumber.foreground": theme.darker,
        "editorCursor.foreground": theme.signal,
        "editor.selectionBackground": theme.darker,
        // The matches of the search, see `search.ts`.
        "editorOverviewRuler.findMatchForeground": `${theme.signal}80`,
      },
    });
  }
  // The theme of Monaco is the one of all its editors.
  onThemeChange((_colors, name) => monaco.editor.setTheme(monacoTheme(name)));
}

/** The owner of the markers of the compiler. */
const MARKER_OWNER = "mucad";

/** Show diagnostics of the compiler as markers in the code, e.g. squiggles below errors. */
export function setDiagnostics(editor: CodeEditor, diagnostics: Diagnostic[]) {
  const model = editor.getModel();
  if (!model) return;
  monaco.editor.setModelMarkers(model, MARKER_OWNER, diagnostics.map(marker));
}

/** Select the range of a diagnostic in the code, scroll to it and focus the editor. */
export function selectDiagnostic(editor: CodeEditor, diagnostic: Diagnostic) {
  const { startLineNo, startColumn, endLineNo, endColumn } = diagnostic;
  const range = new monaco.Range(startLineNo, startColumn, endLineNo, endColumn);
  editor.setSelection(range);
  editor.revealRangeInCenterIfOutsideViewport(range);
  editor.focus();
}

/** The Monaco severities of the severities of diagnostics. */
const MARKER_SEVERITIES: Record<Severity, monaco.MarkerSeverity> = {
  error: monaco.MarkerSeverity.Error,
  warning: monaco.MarkerSeverity.Warning,
  advice: monaco.MarkerSeverity.Hint,
};

/** The Monaco marker of a diagnostic. */
function marker(diagnostic: Diagnostic): monaco.editor.IMarkerData {
  return {
    message: diagnostic.message,
    severity: MARKER_SEVERITIES[diagnostic.severity],
    startLineNumber: diagnostic.startLineNo,
    startColumn: diagnostic.startColumn,
    endLineNumber: diagnostic.endLineNo,
    endColumn: diagnostic.endColumn,
    source: "µcad",
    // The use of a deprecated symbol is crossed out.
    tags: diagnostic.deprecated ? [monaco.MarkerTag.Deprecated] : undefined,
  };
}

/**
 * The container of the suggestions and hovers of all editors in the body, so that they may
 * overlap other panels, e.g. outside of a dock, which clips its panels. Its class gives them
 * the colors of the theme.
 */
let overflowWidgets: HTMLElement | undefined;

/** The container of the suggestions and hovers of all editors, created at the first call. */
function overflowWidgetsNode(): HTMLElement {
  if (!overflowWidgets) {
    overflowWidgets = document.createElement("div");
    overflowWidgets.className = "monaco-editor mucad-editor-widgets";
    document.body.append(overflowWidgets);
  }
  return overflowWidgets;
}

/** Whether the language, the theme and the completion are registered, which is done once. */
let registered = false;

/** Create a µcad code editor in `element`, `onChange` is called after each edit. */
export function createEditor(element: HTMLElement, onChange: (code: string) => void): CodeEditor {
  if (!registered) {
    registerLanguage();
    defineThemes();
    registerCompletion();
    registered = true;
  }
  const editor = monaco.editor.create(element, {
    language: LANGUAGE,
    theme: monacoTheme(themeName()),
    automaticLayout: true,
    minimap: { enabled: false },
    fixedOverflowWidgets: true,
    overflowWidgetsDomNode: overflowWidgetsNode(),
    fontSize: 14,
    tabSize: 4,
  });
  editor.onDidChangeModelContent(() => onChange(editor.getValue()));
  return editor;
}

/**
 * Run `compile` with Ctrl+Enter (Cmd+Enter on macOS), also when the editor has the focus,
 * where Monaco would insert a line otherwise.
 */
export function addCompileShortcut(editor: CodeEditor, compile: () => void) {
  editor.addCommand(monaco.KeyMod.CtrlCmd | monaco.KeyCode.Enter, compile);
}

/**
 * Run `save` with Ctrl+S (Cmd+S on macOS), also when the editor has the focus, instead of
 * saving the page by the browser.
 */
export function addSaveShortcut(editor: CodeEditor, save: () => void) {
  editor.addCommand(monaco.KeyMod.CtrlCmd | monaco.KeyCode.KeyS, save);
}

/**
 * Replace the code of the editor as one edit, which can be undone, unlike `setValue`.
 * The cursor stays at its line and column, as far as they still exist.
 */
export function replaceCode(editor: CodeEditor, code: string) {
  const model = editor.getModel();
  if (!model) return;
  const position = editor.getPosition();
  editor.pushUndoStop();
  editor.executeEdits("format", [{ range: model.getFullModelRange(), text: code }]);
  editor.pushUndoStop();
  if (position) editor.setPosition(model.validatePosition(position));
}

/** The Monaco kinds of the kinds of completions. */
const COMPLETION_KINDS: Record<string, monaco.languages.CompletionItemKind> = {
  library: monaco.languages.CompletionItemKind.Module,
  mod: monaco.languages.CompletionItemKind.Module,
  sketch: monaco.languages.CompletionItemKind.Class,
  part: monaco.languages.CompletionItemKind.Class,
  op: monaco.languages.CompletionItemKind.Method,
  fn: monaco.languages.CompletionItemKind.Function,
  "built-in": monaco.languages.CompletionItemKind.Function,
  const: monaco.languages.CompletionItemKind.Constant,
};

/** The symbols at a line and column (from 1, in UTF-16 code units) of code, e.g. of a session. */
type Complete = (code: string, lineNo: number, column: number) => Promise<Completion[]>;

/** The completions of the code of the editors by their models. */
const completions = new WeakMap<monaco.editor.ITextModel, Complete>();

/**
 * Complete names in the code of `editor` with the symbols of `complete`, e.g. after `::`, and
 * with keywords and types, unless the name is after `::`.
 */
export function addCompletion(editor: CodeEditor, complete: Complete) {
  const model = editor.getModel();
  if (model) completions.set(model, complete);
}

/** Register the completion of all editors, which finds the completion of each editor. */
function registerCompletion() {
  monaco.languages.registerCompletionItemProvider(LANGUAGE, {
    // Paths are completed after `::`, like by the language server.
    triggerCharacters: [":", "."],
    async provideCompletionItems(model, position) {
      const word = model.getWordUntilPosition(position);
      const range = new monaco.Range(
        position.lineNumber,
        word.startColumn,
        position.lineNumber,
        word.endColumn,
      );
      const complete = completions.get(model);
      const symbols = complete
        ? await complete(model.getValue(), position.lineNumber, position.column)
        : [];
      const suggestions: monaco.languages.CompletionItem[] = symbols.map((symbol) => ({
        label: symbol.name,
        kind: COMPLETION_KINDS[symbol.kind] ?? monaco.languages.CompletionItemKind.Variable,
        // Deprecated symbols are crossed out, experimental ones are marked in the detail.
        detail: symbol.stability === "experimental" ? `${symbol.kind} (experimental)` : symbol.kind,
        tags:
          symbol.stability === "deprecated"
            ? [monaco.languages.CompletionItemTag.Deprecated]
            : undefined,
        documentation: symbol.doc ? { value: symbol.doc } : undefined,
        insertText: symbol.name,
        range,
      }));
      const before = model.getLineContent(position.lineNumber).slice(0, word.startColumn - 1);
      if (!before.endsWith("::")) {
        const words = (names: string[], kind: monaco.languages.CompletionItemKind) =>
          names.map((name) => ({ label: name, kind, insertText: name, range }));
        suggestions.push(
          ...words(KEYWORDS, monaco.languages.CompletionItemKind.Keyword),
          ...words(TYPES, monaco.languages.CompletionItemKind.TypeParameter),
        );
      }
      return { suggestions };
    },
  });
}

/** The factors of the steps of literals by the modifiers of the arrow keys. */
const LITERAL_STEPS: [number, number][] = [
  [monaco.KeyMod.Alt, 1],
  [monaco.KeyMod.Alt | monaco.KeyMod.Shift, 10],
];

/**
 * Step the literal under the cursor or at the start of the selection by its digit there, e.g.
 * `12.4mm` for `12.3mm` with the cursor in front of `3`: Alt+↑/↓ by the place of the digit,
 * Alt+Shift+↑/↓ by ten times it.
 *
 * The keys only step a literal, which `literalAt` finds at a line and column, `stepLiteral`
 * steps it by the digit at a cursor in the literal. The stepped digit is selected, so that the
 * next step is of the same digit, consecutive steps are undone at once. `onStep` is called
 * after each step, e.g. to compile the code.
 */
export function addLiteralStepping(
  editor: CodeEditor,
  literalAt: (code: string, lineNo: number, column: number) => Promise<LiteralRange | undefined>,
  stepLiteral: (
    literal: string,
    cursor: number,
    factor: number,
  ) => Promise<SteppedLiteral | undefined>,
  onStep: () => void,
) {
  /** The range of the literal at the start of the selection, and the start of the selection. */
  const literalAtSelection = async () => {
    const model = editor.getModel();
    const position = editor.getSelection()?.getStartPosition();
    if (!model || !position) return undefined;
    const range = await literalAt(model.getValue(), position.lineNumber, position.column);
    if (!range) return undefined;
    const { lineNo, startColumn, endColumn } = range;
    return { range: new monaco.Range(lineNo, startColumn, lineNo, endColumn), position };
  };

  // The keys are only bound on a literal, otherwise they keep their default behavior. Only the
  // answer to the latest selection sets the key.
  const onLiteral = editor.createContextKey<boolean>("mucadLiteral", false);
  let selections = 0;
  editor.onDidChangeCursorSelection(async () => {
    const selection = ++selections;
    const literal = await literalAtSelection();
    if (selection === selections) onLiteral.set(literal !== undefined);
  });

  // The version of the code after the last step: a step of the unchanged code is merged into
  // the undo step of the steps before.
  let steppedVersion: number | undefined;
  const step = async (factor: number) => {
    const model = editor.getModel();
    if (!model) return;
    // A step of code, which has changed meanwhile, e.g. by typing, is not applied.
    const version = model.getVersionId();
    const literal = await literalAtSelection();
    if (!literal || model.getVersionId() !== version) return;
    const { range, position } = literal;
    const cursor = position.column - range.startColumn;
    const stepped = await stepLiteral(model.getValueInRange(range), cursor, factor);
    if (stepped === undefined || model.getVersionId() !== version) return;
    if (model.getAlternativeVersionId() !== steppedVersion) editor.pushUndoStop();
    // The stepped digit is selected, otherwise the literal, e.g. a bool.
    const { startLineNumber: line, startColumn: start } = range;
    const selection =
      stepped.digitStart !== undefined && stepped.digitEnd !== undefined
        ? new monaco.Selection(line, start + stepped.digitStart, line, start + stepped.digitEnd)
        : new monaco.Selection(line, start, line, start + stepped.text.length);
    editor.executeEdits("step-literal", [{ range, text: stepped.text }], [selection]);
    steppedVersion = model.getAlternativeVersionId();
    onStep();
  };
  // The steps are made one after another, so that a step of a held key is not lost.
  let steps = Promise.resolve();
  const queueStep = (factor: number) => {
    steps = steps.then(() => step(factor));
  };
  for (const [modifiers, factor] of LITERAL_STEPS) {
    editor.addCommand(modifiers | monaco.KeyCode.UpArrow, () => queueStep(factor), "mucadLiteral");
    editor.addCommand(
      modifiers | monaco.KeyCode.DownArrow,
      () => queueStep(-factor),
      "mucadLiteral",
    );
  }
}
