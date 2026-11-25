# Sketch caps & knobs

With the knowledge we have gained in the previous chapter,
the remaining sections of the brick (`Cap` and `Knobs`) can be constructed swiftly.

## Cap

The `Cap` is nothing more than a rectangle.
We do not have to define a specific `sketch Cap`, instead we can use an *alias*:

```mu,cap
use Rect as Cap;

Cap(width = 31.8mm, height = 15.8mm);
```

`Rect` will now also be known as `Cap`.

## Knobs

The knobs of the brick are simple circles with a diameter of `4.8mm`.

But `Circle` has an additional parameter `center`, which
is supposed to be a tuple of type `(x: Length, y: Length)`.

A [tuple](mu://ref/tuple) is a collection of named values.

By passing an list of `Length`s to the tuple, we are generating a *list expansion*, which eventually creates `2*4` circles.

We can easily construct a grid with circles via list expansion:

```mu,knobs_list_expansion
Circle(
    d = 4.8mm,
    center = (x = [1..4] * 8mm, y = [1..2] * 8mm),
);
```

However, you will notice the output geometry is not centered.
To fix this, we can use the operation `center()`.
By default, if we do not pass any arguments to operation, it will center the object to origin.

```mu,knobs_center
Circle(
    d = 4.8mm,
    center = (x = [1..4] * 8mm, y = [1..2] * 8mm),
).std::ops::center();
```

The code looks much clearer now.

### `sketch Knobs`

Let's create a sketch for the knobs:

```mu,knobs
sketch Knobs(diameter = 4.8mm) {
    Circle(
        d = 4.8mm,
        center = (x = [1..4] * 8mm, y = [1..2] * 8mm),
    ).std::ops::center();
}

Knobs();
```

We now have all the sketches we need!
Let's move on and bring them together...
