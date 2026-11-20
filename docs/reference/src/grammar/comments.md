# Comments

Comments are ignored by the compiler, doc comments document symbols.

<!-- TODO: Write this section. -->

**To cover:**

- Line comments `// …` and block comments `/* … */`
- Doc comments `///` in front of a definition, and inner doc comments `//!` of a module or file
- Markdown in doc comments and how docs are generated
- How the formatter wraps comments

## Comments

```mu,comments?mode=compile
//! This file shows comments.

/// A constant with a doc comment.
const SIZE = 10mm; // A line comment.

/* A block comment. */
```
