# Inline Identifiers

A positional argument, which is a name, matches the parameter of the same name.

<!-- TODO: Write this section. -->

**To cover:**

- `Circle(radius)` with a variable `radius` is `Circle(radius = radius)`
- Short names of inline identifiers

## Inline identifier

```mu,inline_identifier?mode=compile
use std::geo2d::*;

radius = 5mm;
Circle(radius);
```
