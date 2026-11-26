# Union operation

We can combine the frame and the struts into a single geometry by using the
[`union`](mu://std/ops/union) operation or the `|` operator.

The code with the whole 2D geometry of the brick's base will look like this:

```mu,operations
use std::geo2d::*; // Import both `Frame` and `Ring`.

thickness = 1.2mm;
width     = 31.8mm;
height    = 15.8mm;
frame     = Frame(width, height, thickness);
struts    = Ring(outer_diameter = 6.51mm, inner_diameter = 4.8mm).translate(x = [-1..1] * 8mm);

frame | struts; // We could also write `{ frame; struts; }.union()` but the `|` operator is more
                // idiomatic.
```

If you export the code, you will see a frame and the structs combined into a single object.
