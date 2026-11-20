# Building Code

Building code creates the models of a workbench from its parameters.

<!-- TODO: Write this section. -->

**To cover:**

- The statements after the initializers
- The models of expression statements are the children of the workbench's model
- Local variables, `if` and calls of other workbenches

## Building code

```mu,building_code?mode=compile
use std::geo2d::*;

sketch Ring(outer: Length, inner: Length) {
    Circle(r = outer) - Circle(r = inner);
}

Ring(5mm, 3mm);
```
