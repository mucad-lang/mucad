// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import * as monaco from "monaco-editor/editor/editor.api";
import type { CodeEditor } from "./editor";

/** What to search for in the code. */
export interface SearchQuery {
  /** The searched text, or a regular expression with `regex`. */
  text: string;
  /** Whether upper and lower case must match. */
  matchCase: boolean;
  /** Whether only whole words match, e.g. not `cube` in `rounded_cube`. */
  wholeWord: boolean;
  /** Whether the text is a regular expression of JavaScript. */
  regex: boolean;
}

/** The characters between words, like in Monaco, without `_`, which is part of names. */
const WORD_SEPARATORS = "`~!@#$%^&*()-=+[{]}\\|;:'\",.<>/?";

/** The decoration of the matches, see `editor.css`. */
const MATCH: monaco.editor.IModelDecorationOptions = {
  className: "mucad-search-match",
  stickiness: monaco.editor.TrackedRangeStickiness.NeverGrowsWhenTypingAtEdges,
  overviewRuler: {
    // The color of the theme of the editor, see `editor.ts`.
    color: { id: "editorOverviewRuler.findMatchForeground" },
    position: monaco.editor.OverviewRulerLane.Center,
  },
};

/** The decoration of the current match, which is selected. */
const CURRENT_MATCH: monaco.editor.IModelDecorationOptions = {
  ...MATCH,
  className: "mucad-search-current",
};

/**
 * The search in the code of an editor: its matches are highlighted, the current one is
 * selected, and they can be replaced. The matches follow the edits of the code.
 */
export class EditorSearch {
  private query: SearchQuery = { text: "", matchCase: false, wholeWord: false, regex: false };
  private matches: monaco.Range[] = [];
  private decorations: monaco.editor.IEditorDecorationsCollection;
  private listeners: monaco.IDisposable[];
  /** The invalid regular expression of the query, if it is one. */
  error?: string;

  /** Search in `editor`, `onChange` is called, after the matches or the current match changed. */
  constructor(
    private editor: CodeEditor,
    private onChange: () => void,
  ) {
    this.decorations = editor.createDecorationsCollection();
    this.listeners = [
      editor.onDidChangeModelContent(() => this.update()),
      editor.onDidChangeModel(() => this.update()),
      editor.onDidChangeCursorSelection(() => this.highlight()),
    ];
  }

  /** The number of matches. */
  get count(): number {
    return this.matches.length;
  }

  /** The index of the current match, which is selected, `-1` without one. */
  get current(): number {
    const selection = this.editor.getSelection();
    return selection ? this.matches.findIndex((match) => match.equalsRange(selection)) : -1;
  }

  /** Search for `query`, and select its first match from the cursor on. */
  search(query: SearchQuery) {
    this.query = query;
    this.update();
    const position = this.editor.getSelection()?.getStartPosition();
    const index = position
      ? this.matches.findIndex((match) => !match.getStartPosition().isBefore(position))
      : -1;
    if (this.matches.length > 0) this.select(index < 0 ? 0 : index);
  }

  /** Select the next match after the selection, after the last one the first one. */
  next() {
    const selection = this.editor.getSelection();
    if (!selection || this.matches.length === 0) return;
    const end = selection.getEndPosition();
    const index = this.matches.findIndex((match) => end.isBeforeOrEqual(match.getStartPosition()));
    this.select(index < 0 ? 0 : index);
  }

  /** Select the previous match before the selection, before the first one the last one. */
  previous() {
    const selection = this.editor.getSelection();
    if (!selection || this.matches.length === 0) return;
    const start = selection.getStartPosition();
    const count = this.matches.length;
    // The match before the first one, which does not end before the selection.
    const after = this.matches.findIndex((match) => !match.getEndPosition().isBeforeOrEqual(start));
    const index = (after < 0 ? count : after) - 1;
    this.select(index < 0 ? count - 1 : index);
  }

  /**
   * Replace the current match by `replacement`, and select the next match. Without a current
   * match, the next match is only selected. With a regular expression, `$1` is its first group.
   */
  replace(replacement: string) {
    const index = this.current;
    const match = this.matches[index];
    const model = this.editor.getModel();
    if (!match || !model) return this.next();
    const text = this.replacement(model.getValueInRange(match), replacement);
    this.editor.executeEdits("search", [{ range: match, text }]);
    // The edit updated the matches, the next one starts after the replacement.
    const end = model.getPositionAt(model.getOffsetAt(match.getStartPosition()) + text.length);
    this.editor.setPosition(end);
    this.next();
  }

  /** Replace all matches by `replacement` as one edit, which can be undone. */
  replaceAll(replacement: string) {
    const model = this.editor.getModel();
    if (!model || this.matches.length === 0) return;
    const edits = this.matches.map((range) => ({
      range,
      text: this.replacement(model.getValueInRange(range), replacement),
    }));
    this.editor.pushUndoStop();
    this.editor.executeEdits("search", edits);
    this.editor.pushUndoStop();
  }

  /** Remove the highlights and stop following the edits, e.g. after closing the search. */
  dispose() {
    this.decorations.clear();
    for (const listener of this.listeners) listener.dispose();
  }

  /** The replacement of the matched `text`, with the groups of a regular expression. */
  private replacement(text: string, replacement: string): string {
    if (!this.query.regex) return replacement;
    return text.replace(new RegExp(this.query.text, this.query.matchCase ? "" : "i"), replacement);
  }

  /** Select the match `index` and scroll to it. */
  private select(index: number) {
    const match = this.matches[index];
    if (!match) return;
    this.editor.setSelection(match);
    this.editor.revealRangeInCenterIfOutsideViewport(match);
  }

  /** Find the matches in the code again, e.g. after an edit. */
  private update() {
    const model = this.editor.getModel();
    this.error = undefined;
    this.matches = [];
    const { text, matchCase, wholeWord, regex } = this.query;
    if (model && text) {
      try {
        if (regex) new RegExp(text);
        this.matches = model
          .findMatches(text, false, regex, matchCase, wholeWord ? WORD_SEPARATORS : null, false)
          .map((match) => match.range)
          // An empty match of a regular expression, e.g. of `x*`, can be neither seen nor replaced.
          .filter((range) => !range.isEmpty());
      } catch (error) {
        this.error = error instanceof Error ? error.message : String(error);
      }
    }
    this.highlight();
  }

  /** Highlight the matches, the current one differently. */
  private highlight() {
    const current = this.current;
    this.decorations.set(
      this.matches.map((range, index) => ({
        range,
        options: index === current ? CURRENT_MATCH : MATCH,
      })),
    );
    this.onChange();
  }
}
