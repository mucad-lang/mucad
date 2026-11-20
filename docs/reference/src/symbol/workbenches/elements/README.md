# Workbench Elements

A workbench consists of initializers, initialization code, building code and properties.

<!-- TODO: Write this section. -->

**To cover:**

- The order of the elements in the body
- Which statements are allowed in which element

## Elements

```mu,workbench_elements?mode=compile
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
