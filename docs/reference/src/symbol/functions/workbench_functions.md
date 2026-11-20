# Workbench Functions

Workbench functions are defined in a workbench and are only visible in it.

<!-- TODO: Write this section. -->

**To cover:**

- Functions in workbenches and what they can access
- Workbench functions, which return models

## Workbench function

```mu,workbench_function?mode=compile
use std::geo2d::*;

sketch Ring(outer: Length, inner: Length) {
    fn disc(r: Length) {
        return Circle(r);
    }

    disc(outer) - disc(inner);
}

Ring(5mm, 3mm);
```
