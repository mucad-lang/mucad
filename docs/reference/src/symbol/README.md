# Symbols

Symbols are the named items of a program, e.g. functions, workbenches, modules and constants.

<!-- TODO: Write this section. -->

**To cover:**

- What creates a symbol: definitions, `use` aliases, source files
- Paths `a::b::c`, `super::` and the root of a library
- How names are resolved, and the errors of unknown or ambiguous names
- Libraries, e.g. `std`, and the builtin library `__mu`

## Prelude

The symbols of the prelude of the standard library can be used by name. Own symbols have
priority over the prelude.

```mu,prelude?mode=compile
Circle(radius = 1mm).translate(x = 1mm).hull();
Rect(10mm).extrude(height = 1mm);
Circle(radius = 1mm).translate(x = 2mm).revolve(90°);
Circle(radius = 1mm).rotate(45°).scale(2.0);
Circle(radius = 1mm).extrude(height = 1mm).orient(v = (x = 1.0, y = 0.0, z = 0.0));
assert(true);
assert_eq(1, 1);
print("prelude");
```

```mu,prelude_shadowed?mode=compile
fn assert_eq(a: Integer, b: Integer) {}
assert_eq(1, 2);
```

## Locals and calls

A local variable cannot be called, so it does not hide a function or an operation of the same
name.

```mu,locals_and_calls?mode=compile
use std::ops::*;

center = (x = 1mm, y = 0mm);
Circle(radius = 1mm, center).center();

fn double(x: Integer) -> Integer { x * 2 }
double = 3;
assert_eq(double(double), 6);
```
