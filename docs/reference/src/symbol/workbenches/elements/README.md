# Workbench Elements

A workbench element can be of *initialize*, *building code* and *properties*.

```mu,workbench_elements
use std::geo2d::*;

sketch Disc(radius: Length) {
    // Initializer
    init(diameter: Length) {
        radius = diameter / 2;
    }

    // Building code with a property
    prop area = radius * radius * std::math::PI;
    Circle(radius);
}

Disc(d = 4mm);
```

<!-- TODO -->
