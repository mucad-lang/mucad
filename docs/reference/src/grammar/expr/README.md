# Expressions

An expression is evaluated to a value, e.g. a number, a list, a tuple or a model.

<!-- TODO: Write this section. -->

**To cover:**

- Kinds of expressions: literals, lists, tuples, operations, calls, element access, bodies, `if`
- Bracketed expressions `( )` vs. tuples
- Calls and method calls, e.g. `Circle(r = 5mm).extrude(2mm)`
- Element access: tuple fields `.x`, list elements `[0]`, attributes `#color`, properties of models
- Body expressions `{ … }` and their value (the tail expression or the models)
- `if`/`else if`/`else` as expression

## Expressions

```mu,expressions
use std::geo2d::*;

size   = 10mm;
half   = size / 2;
point  = (x = half, y = 0mm);
circle = Circle(r = half).translate(x = point.x);
kind   = if size > 5mm {
    "large"
} else {
    "small"
};
```
