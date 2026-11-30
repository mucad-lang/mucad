# Building Code

The *building code* is a list of a statements to create the models of a workbench from its parameters.

```mu,building_code
use std::geo2d::*;

sketch Ring(outer: Length, inner: Length) {
    Circle(r = outer) - Circle(r = inner); // The building code of the workbench.
}

Ring(5mm, 3mm); // Building code of a source file.
```

<!-- TODO -->
