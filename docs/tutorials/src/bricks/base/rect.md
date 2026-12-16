# Creating Rectangles

To construct a frame, we first have to construct a rectangle. In µcad, we use a sketch with
the name [`Rect`](std::geo2d::Rect).

Open the [playground](https://play.mucad.org) and enter the following code:

```mu,rect
Rect(width = 31.8mm, height = 15.8mm);
```

The above statement constructs a *sketch* [`Rect`](std::geo2d::Rect)
with the parameters `width` and `height` and their values `31.8mm` and `15.8mm`, respectively.

All values are attached to a unit (like `mm` in the above code).
Units are a core syntax feature of µcad.
A unit implicitly defines the type (e.g. using `mm` will lead to a `Length` type).

In µcad, statements end with a semicolon (`;`).
Executing this statement will eventually construct the rectangle.

## Creating a second rectangle

Like the outer frame, the inner frame is a `Rect` too:

```mu,inner
thickness = 1.2mm;
Rect(width = 31.8mm - 2 * thickness, height = 15.8mm - 2 * thickness);
```

We have defined a new value `thickness = 1.2mm` to store the frame's wall thickness.
Then, we construct a rectangle by taking the original width and height and subtracting
twice the `thickness` from both.

We can now output the inner and outer geometry simultaneously.
Similar to the `thickness = 1.2mm`, we also assign `width` and `height` their respective
values to shorten the code:

```mu,inner_outer
thickness = 1.2mm;
width     = 31.8mm;
height    = 15.8mm;

Rect(width, height);
Rect(width = width - 2 * thickness, height = height - 2 * thickness);
```

Because the arguments we give to the first `Rect()` exactly match its parameter
names, we do not need to write extra parameter names here.
It prevents us from having to write the argument names twice:

```mu
width  = 31.8mm;
height = 15.8mm;

Rect(width = width, height = height);
```

Although the measurements of these rectangles are correct, our intention was to create a
frame in which both rectangles define the boundary of the frame.

To achieve this, we will use an *operation* to combine them.
