# Lexical Structure

The source code of µcad is UTF-8 text, which is split into tokens: identifiers, keywords, literals, operators and punctuation, separated by whitespace and comments.

<!-- TODO: Write this section. -->

**To cover:**

- Source encoding (UTF-8), file extension `.mu`
- Whitespace and line breaks are insignificant, except to separate tokens
- Identifiers: allowed characters, case sensitivity, reserved names, `__mu` builtins
- Unicode in identifiers and units, e.g. `µm`, `°`, `mm²`
- Number literals and the units directly behind them, e.g. `4.2mm`
- String tokens and escape sequences, see [Format Strings](../grammar/expr/format_string.md)
- Comments, see [Comments](../grammar/comments.md)
