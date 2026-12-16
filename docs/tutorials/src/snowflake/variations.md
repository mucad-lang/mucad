# Variations

In nature, no two snowflakes are alike.
We can simulate this by introducing a new parameter to vary the shape of the snowflake.

```mu,variation
const ANGLE     = 60°;
const THICKNESS = 0.5mm;

sketch Branch(length: Length, n: Integer, i = 0, j = 1) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = 100% * length / (2 * i * j); // Change the 100% in the playground.
        Branch(l, n, i, j).rotate([ANGLE, -ANGLE]).translate(x = j * length / (n + 1));
    }
}
```

Press the `Edit` button and change `100%` into a custom value, like `50%` and see how it affect the shape of the snowflake.

Afterwards, we add the `ratio: Scalar` parameter to `sketch` and replace it with original `100%`. 

Then, we call the `Snowflake` sketch with a list of ratios to create variations.
By default, the snowflake will be constructed on top of eachother.
Hence, we need to [`align`](std::ops::align) the variations accordingly.

```mu,variation_ratio
const ANGLE     = 60°;
const THICKNESS = 0.5mm;

sketch Branch(length: Length, ratio: Scalar, n: Integer, i = 0, j = 1) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = ratio * length / (2 * i * j); // Multiply with ratio.
        Branch(l, ratio, n, i, j).rotate([ANGLE, -ANGLE]).translate(x = j * length / (n + 1));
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
