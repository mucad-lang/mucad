# A recursive tree

Recursion is defined by recursion.
In our case, this means we call the `sketch Branch` within itself.
By using recursion, we can generate a fractal-like, complex snowflake.

```mu,no_recursion
const ANGLE = 60°;

sketch Branch(length: Length) {
    std::geo2d::Segment(length);

    // Construct two twigs using list expansion.
    l = length / 2;
    std::geo2d::Segment(l)
        .rotate([-ANGLE, ANGLE]) // A twig on each side.
        .translate(x = l);
}
```

Therefore, we need:
* a maximum number of recursions, e.g. `n = 2`.
* a recursion level counter `i` that is incremented for each recursion.
* a break condition `i < n`.

If we introduce these to our `sketch Branch`, the code will be structured like this:

```mu,recursion
const ANGLE = 60°;

sketch Branch(
    /// Length of the branch.
    length: Length,
    /// The number of recursions.
    n: Integer,
    /// Recursion level counter.
    i = 0,
) {
    std::geo2d::Segment(length);

    // The break condition
    if i < n {
        i = i + 1; // Increment recursion level
        l = length / 2 / i; // Decrease length with each step.

        // Now call `Branch` recursively.
        Branch(l, n, i).rotate([ANGLE, -ANGLE]).translate(x = l);
    }
}
```

> [!NOTE]
> Without a break condition, the recursion will run infinitely!

We can construct a tree without `for` loops.

Now, we want to construct several pairs of twigs.
For this purpose, we introduce another recursion variable `j`.

```mu,recursion_twigs
const ANGLE = 60°;

sketch Branch(length: Length, n: Integer, i = 0, j = 1) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = length / (2 * i * j); // Decrease the length the higher `i` and `j`.
        Branch(l, n, i, j).rotate([ANGLE, -ANGLE]).translate(x = j * length / (n + 1));
    }
}
```

Now, let's put this into our snowflake sketch:

```mu
const ANGLE     = 60°;
const THICKNESS = 0.5mm;

sketch Branch(length: Length, n: Integer, i = 0, j = 1) {
    std::geo2d::Segment(length);

    if i < n {
        i = i + 1;
        l = length / (2 * i * j);
        Branch(l, n, i, j).rotate([ANGLE, -ANGLE]).translate(x = j * length / (n + 1));
    }
}

sketch Snowflake(radius = 30mm, n = 2) {
    use std::ops::*;
    branch = Branch(radius, n, j = [1..n]);
    branch.polar_array(6).buffer(THICKNESS);
}

#[color = "white"]
Snowflake();
```

> [!WARNING]
> Using values for `n` larger than `2` will take a long time to compute.
