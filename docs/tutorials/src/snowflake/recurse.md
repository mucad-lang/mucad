# A recursive tree

Recursion is defined by recursion.
In our case, this means we call the `sketch Branch` within itself.

```mu
const ANGLE = 60°;

sketch Branch(length: Length, n: Integer, i = 0) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = length / 2 / i; // Decrease the length the higher `i`
        Branch(l, n, i).rotate([ANGLE, -ANGLE]).translate(x = l);
    }
}

Branch(50mm, 2);
```

We need a number of recursion `n` and a recursion index `i`.
Moreover, the need a break condition `if i < n`, to define where to stop.

> [!NOTE]
> Without a break condition, the loop with run infinitely!

We can construct a tree without for loops.

Now, we want to construct several pairs of twigs.
Therefore, we introduce another recursion variable `j`.

```
const ANGLE = 60°;

sketch Branch(length: Length, n: Integer, i = 0, j = 1) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = length / 2 / j / i;
        Branch(l, n, i, j = [1..n])
            .rotate([ANGLE, -ANGLE])
            .translate(x = j * length / (n + 1));
    }
}

n = 2;
Branch(50mm, n, j = [1..n]);
```

Now, lets put this into our snowflake sketch:

```mu
const ANGLE     = 60°;
const THICKNESS = 0.5mm;

sketch Branch(length: Length, ratio: Scalar, n: Integer, i = 0, j = 1) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = length / 2 / j / i * ratio;
        Branch(l, n, i, j = [1..n]).rotate([ANGLE, -ANGLE]).translate(x = j * length / (n + 1));
    }
}

sketch Snowflake(radius = 30mm, n = 2) {
    use std::ops::*;
    branch = Branch(radius, 100%, n, j = [1..n]);
    branch.polar_array(6).buffer(THICKNESS);
}

#[color = "white"]
Snowflake();
```

> [!WARNING]
> Using values for `n` larger than `2` will take a long time to compute.
