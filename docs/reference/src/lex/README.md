# Lexical Structure

At the beginning of the processing of a µcad program into a geometry, the µcad source is processed
as UTF-8 text into a list of *tokens*.

These tokens can be categorized into 8 groups:

| Group          | Examples                                      |
| -------------- | --------------------------------------------- |
| Whitespace     | Spaces, tabs and line breaks                  |
| Comments       | `// line`, `/* block */`, `/// doc`           |
| Keywords       | `fn`, `sketch`, `use`                         |
| Identifiers    | `width`, `Circle`, `std`                      |
| Literals       | `42`, `5mm`, `true`, `"text"`                 |
| Format strings | `"r = {r}"`                                   |
| Sigils         | `;`, `::`, `(`, `)`, `{`, `}`, `#`, `@`, `->` |
| Operators      | `+`, `-`, `*`, `\|`, `==`, `!`                |

The tokens of a short example:

```mu,tokens
/// A disc.
sketch Disc(r: Length) {
    std::geo2d::Circle(r);
}

Disc(r = 5mm);
```

- *Comment:* `/// A disc.`
- *Keyword:* `sketch`
- *Identifiers:* `Disc`, `r`, `Length`, `std`, `geo2d`, `Circle`
- *Literal:* `5mm`
- *Sigils:* `(`, `:`, `)`, `{`, `::`, `;`, `}`
- *Operator:* `=` of the named argument
