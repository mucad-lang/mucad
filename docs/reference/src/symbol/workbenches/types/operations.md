# Operations

An operation transforms the models, which it is called on, which are its `@input`.

<!-- TODO: Write this section. -->

**To cover:**

- `op name(…) { … }` and the method call syntax `model.name(…)`
- The marker `@input`
- Operations of the standard library, e.g. `translate`, `rotate`, `extrude`

## Operation

```mu,operation?mode=compile
use std::ops::*;

op twice(distance: Length) {
    @input.translate(x = [0mm, distance]);
}

std::geo2d::Circle(r = 2mm).twice(5mm);
```
