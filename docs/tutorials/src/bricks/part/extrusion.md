# Extrude into 3D

Now, we want to convert the three 2D sketches into a 3D geometry part.
This can be achieved by *extrusion*.
The corresponding µcad operation is called [`std::ops::extrude`](../libs/std/ops/extrude.md).

As a first example, let's take the cap of the brick and extrude it by `1.0mm` into 3D:

```mu,extrude_cap
use Rect as Cap;

width = 15.8mm;
height = 31.8mm;

Cap(width, height).extrude(1.0mm);
```

This will create a box with dimensions 15.8 ⨯ 31.8 ⨯ 1.0 mm.

Note that with `extrude()` we will extrude along Z-axis by default.
