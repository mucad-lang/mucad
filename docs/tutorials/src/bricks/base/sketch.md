# Create a sketch for the base

## Definition of our first sketch

Let's *encapsulate* the construction of the frame into a `sketch` workbench called `Base`.

```mu,base
use std::geo2d::*;

sketch Base(width: Length, height: Length, thickness = 1.2mm) {
    frame = Frame(width, height, thickness);
    struts = Ring(outer_diameter = 6.51mm, inner_diameter = 4.8mm)
        .translate(x = [-1..1] * 8mm);
    frame | struts;
}

Base(width = 31.8mm, height = 15.8mm);
```

If we examine the syntax of the above example, we can see the following things:

* Names of sketches are commonly written in `PascalCase`, starting with a capital letter.
* The sketch `Base` has 3 parameters `width`, `height` and `thickness`. Together they are
  called the *building plan* of `Base`.
* `width` and `height` have the type `Length` and no default value, they are *required*.
* `thickness` is also of type `Length`, but implicitly, because we have defined a default value `1.2mm`
  which is a `Length` of unit `mm`.
* The body `{ ... }` of `Base` constructs the actual geometry.
* `Base(width = 15.8mm, height = 31.8mm)` is a call of the sketch.

And the best part: We don't even need additional value stores for our measures like `thickness`, `width` etc.
Every measure has a meaningful name in the parameters.
This makes the code clearer and changes easier.
