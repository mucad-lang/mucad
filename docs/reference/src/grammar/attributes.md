# Attributes

Attributes attach information to a statement, e.g. a color to a model or a version to a definition.

<!-- TODO: Write this section. -->

**To cover:**

- Outer attributes `#[…]` in front of a statement and inner attributes `#![…]` of a module or file
- Forms: tags `#[name]`, values `#[name = value]` and commands `#[name(arguments)]`
- Several attributes in one `#[a, b = 1]` or in several lines
- Attribute values must be constant expressions
- Which attributes exist, see [Attributes](../symbol/attributes/README.md)

## Attributes

```mu,attributes?mode=compile
use std::geo2d::*;

#[color = "red"]
Circle(r = 5mm);

#[export("square.svg")]
Rect(10mm);
```
