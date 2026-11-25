# Putting it together

Below is the code of sketches of the three components which we now successfully have defined:

```mu,overview
use std::geo2d::*;
use std::ops::*;

const SPACING = 8mm;

sketch Base(width: Length, height: Length) {
    thickness = 1.2mm;
    frame = Frame(width, height, thickness);
    struts = Ring(outer_diameter = 6.51mm, inner_diameter = 4.8mm)
        .translate(x = [1..3] * SPACING)
        .center();
    frame | struts;
}

use Rect as Cap;

sketch Knobs() {
    Circle(
        diameter = 4.8mm,
        center = (x = [1..4] * SPACING, y = [1..2] * SPACING),
    ).center();
}
```

<mucad-codesnippet layout="viewer-only" src="construction.mu">
</mucad-codesnippet>

Across our Brick universe, a constant spacing of `8mm` is supposed to be used everywhere.
To address this we can store it in a *constant* named `SPACING` using the `const` keyword.

This makes `SPACING` available in all sketches within that file (or *module*).
The name of a constant must be in capital letters.
It can be used from within the current module/file and from all sketches and parts within that module.

In the next steps, we want to create a 3D geometry.
