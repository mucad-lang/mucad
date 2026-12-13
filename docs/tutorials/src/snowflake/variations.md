# Variations

Now, lets introduce some variations by a `ratio: Scalar` parameter and call the `Snowflake` sketch
with a list of ratio to create variations. We need to align the variations accordingly.

```mu
const ANGLE     = 60°;
const THICKNESS = 0.5mm;

sketch Branch(length: Length, ratio: Scalar, n: Integer, i = 0, j = 1) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = length / 2 / j / i * ratio; // Multiply with ratio.
        Branch(l, ratio, n, i, j = [1..n])
            .rotate([ANGLE, -ANGLE])
            .translate(x = j * length / (n + 1));
    }
}

sketch Snowflake(radius = 30mm, ratio = 100%, n = 2) {
    use std::ops::*;
    branch = Branch(radius, ratio, n, j = [1..n]);
    branch.polar_array(6).buffer(THICKNESS);
}

use std::ops::*;

// Create 4 snowflakes.
n = 4;

#[color = "white"]
Snowflake(ratio = [1..n] / n).align(X, 1mm).center();
```
