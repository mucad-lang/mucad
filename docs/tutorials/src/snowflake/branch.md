# A branch

The snowflake is now only lines without a thickness.
We can use the [`buffer`](`std::ops::buffer`)

```mu
const THICKNESS = 0.5mm;

sketch Snowflake(radius = 30mm) {
    use std::ops::polar_array;
    use std::ops::buffer;
    branch = std::geo2d::Segment(length = radius);
    branch.polar_array(6).buffer(THICKNESS);
}

#[color = "white"]
Snowflake(); // We need to call the `Snowflake` sketch.
```

We want to have sub-branches.

```mu
const THICKNESS = 0.5mm;

sketch Branch(length: Length) {
    std::geo2d::Segment(length);
}

sketch Snowflake(radius = 30mm) {
    use std::ops::*; // Let's use all operations inside this sketch.
    branch = Branch(radius);
    branch.polar_array(6).buffer(THICKNESS);
}

#[color = "white"]
Snowflake();
```
