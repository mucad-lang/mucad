# Comments

Comments are code annotations for readers of µcad code.

```mu,comments
//! This file shows comments.

/// A constant with a doc comment.
const SIZE = 10mm; // A line comment.

/* A block comment. */
```

There are four syntax variants for comments, with different semantics:

* Line comments: `//`. These comments will be ignored by the compiler.
* Block comments: `/* ... */`. These comments will be ignored by the compiler.
* Doc comments: `///`. These comments will be attached to a definition.
* Inner doc comments: `//!`. These comments are attached from inside a definition.
