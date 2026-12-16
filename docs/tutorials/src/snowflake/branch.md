# A branch

The snowflake is now just lines with no thickness.
We can use the [`buffer`](`std::ops::buffer`) operation in order to turn it into a shape with a thickness.

```mu,thickness
const THICKNESS = 0.5mm;

sketch Snowflake(radius = 30mm) {
    // Let's use all operations inside this sketch via `*`.
    use std::ops::*;
    branch = std::geo2d::Segment(length = radius);
    branch.polar_array(6).buffer(THICKNESS);
}

#[color = "white"]
Snowflake(); // We need to call the `Snowflake` sketch.
```

To create a `branch`, we can have a separate `sketch Branch`, which will draw the segments. Our
`sketch Snowflake` calls the `sketch Branch` and applies the [`polar_array`](std::ops::polar_array)
and [`buffer`](std::ops::buffer).

```mu,branch_sketch
const THICKNESS = 0.5mm;

sketch Branch(length: Length) {
    std::geo2d::Segment(length);
}

sketch Snowflake(radius = 30mm) {
    use std::ops::*;
    branch = Branch(radius);
    branch.polar_array(6).buffer(THICKNESS);
}

#[color = "white"]
Snowflake();
```

In the next step, we will create twigs for each branch.
