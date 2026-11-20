# Statements

Statements are the steps of a program, of a workbench or of a function, separated by `;`.

<!-- TODO: Write this section. -->

**To cover:**

- Expression statements, e.g. a call, which creates a model
- Assignments `name = expression;` and with a type `name: Length = …;`
- Constants `const NAME = …;` and properties `prop name = …;`
- `use` statements, see [Aliases](../symbol/use.md)
- `return` in functions
- The tail expression of a body, without `;`
- Which statements are allowed where, e.g. no `prop` in functions

## Statements

```mu,statements?mode=compile
use std::geo2d::*;

const SIZE = 10mm;
half: Length = SIZE / 2;
Circle(r = half);
```
