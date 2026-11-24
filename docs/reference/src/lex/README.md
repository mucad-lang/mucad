# Lexical Structure

At the beginning of the processing of a µcad program into a geometry, the µcad source is processed as UTF-8 text into a list of *tokens*.

These tokens can categorized into 8 groups:

1) Whitespace
2) Comments
3) Keywords
4) Identifiers
5) Literals
6) Format strings
7) Sigils
8) Operators



<!-- TODO: Write this section. -->

**To cover:**

- Source encoding (UTF-8), file extension `.mu`
- Whitespace and line breaks are insignificant, except to separate tokens
- Identifiers: allowed characters, case sensitivity, reserved names, `__mu` builtins
- Unicode in identifiers and units, e.g. `µm`, `°`, `mm²`
- Number literals and the units directly behind them, e.g. `4.2mm`
- String tokens and escape sequences, see [Format Strings](../grammar/expr/format_string.md)
- Comments, see [Comments](../grammar/comments.md)
