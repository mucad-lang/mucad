# Creating a second rectangle

Like the outer frame, the inner frame is a `Rect` too:

```mu,inner
thickness = 1.2mm;
Rect(
    width = 31.8mm - 2 * thickness,
    height = 15.8mm - 2 * thickness,
);
```

We have defined a new value `thickness = 1.2mm` to store the frame's wall thickness.
Then, we construct a rectangle by taking the original width and height and subtracting
twice the `thickness` from both.

We can now output the inner and outer geometry simultaneously.
Similar to the `thickness = 1.2mm`, we also assign `width` and `height` their respective
values to shorten the code:

```mu,inner_outer
thickness = 1.2mm;
width = 31.8mm;
height = 15.8mm;

Rect(width, height);
Rect(width = width - 2 * thickness, height = height - 2 * thickness);
```

Because the arguments we give to the first `Rect()` match exactly the parameter
names of it we do not need to write extra parameter names here.
It prevents us from having to write the argument names twice:

```mu
Rect(width = width, height = height);
```

Although the measurements of these rectangles are correct, our intention was to create a
frame in which the both rectangles define the boundary of the frame.

To achieve this, we will use an *operation* to combine them.
