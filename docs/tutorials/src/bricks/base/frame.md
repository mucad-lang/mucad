# Creating the frame

The frame consists of an outer and an inner rectangle.

The outer frame is a rectangle with a `width = 31.8mm` and a `height = 15.8mm`.
From that we will derive the inner frame by using `thickness = 1.2mm` as a parameter.

## Grouping statements

The first step is to bundle the rectangles into a *group* with curly brackets `{}`.
So let's put some around the frame's rectangles.

```mu,group
thickness = 1.2mm;
width     = 31.8mm;
height    = 15.8mm;
{
    Rect(width, height);
    Rect(width = width - 2 * thickness, height = height - 2 * thickness);
}
```

As you can see, there is no `;` after the braces.

The visual output did not change by using the group braces.
However, now we can combine both rectangles by using an *operation*.

## Manipulate geometry with *Operations*

In µcad, the operation to *subtract a geometry* from another is called [`subtract`].
In our case, we want to subtract the *inner part* from the *outer part* in our frame group:

```mu,subtract
thickness = 1.2mm;
width     = 31.8mm;
height    = 15.8mm;
{
    Rect(width, height);
    Rect(width = width - 2 * thickness, height = height - 2 * thickness);
}.subtract(); // Apply the operation.
```

Now the semicolon is back, because we added the operation.

# Naming models

During the design process, we will add more geometry to our design.
Therefore, it is useful to identify each sub-geometry by a name.
Next, we want to give the rectangle a name `outer`, so we can identify it more easily:

```mu,assignment
outer = Rect(width = 31.8mm, height = 15.8mm);
```

By adding `outer =` to the call `Rect(..)`, we have an *assignment*. Now,
the output rectangle will be stored in the value `outer`. H
However, when you try to export the code from the viewer, you will notice that nothing is shown and nothing is exported either.

Why? Because in µcad, assignments are not part of the output geometry.
A second statement `outer;` is needed to output the geometry stored in the `outer` value.

```mu,output
outer = Rect(width = 31.8mm, height = 15.8mm);
outer;
```

Naming the rectangles leads to better readability, but the code will get quite a bit longer,
because for each rectangle we now need a second statement to render it.

This makes more sense if you use an *Operator* (`-`) instead of an *Operation* ([`subtract`](std::ops::subtract)) to
combine them.

```mu,operator
thickness = 1.2mm;
width     = 31.8mm;
height    = 15.8mm;

// name both rectangles
outer = Rect(width, height);
inner = Rect(width = width - 2 * thickness, height = height - 2 * thickness);

// what was { .. }.subtract() before:
outer - inner;
```

# Finish the frame

Now we have successfully created a model which describes the frame by the difference of two
rectangles.

At first glance, it might seem a bit cumbersome to go through multiple steps just to create a simple
frame.

However, this example was intentionally designed to introduce you to the fundamental concepts of
µcad - such as *workbenches*, *operations* and *groups*. Those foundational steps give you a clearer
understanding of how µcad works under the hood.

Fortunately, µcad has a ready-to-go sketch in the `std` library to construct a frame geometry like
the one we have constructed: the [`std::geo2d::Frame`](std::geo2d::Frame) sketch.
Using it, we can achieve the same result as before but with a much simpler expression:

```mu,frame
thickness = 1.2mm;
width     = 31.8mm;
height    = 15.8mm;

// Construct a frame
std::geo2d::Frame(width, height, thickness);
```

Instead of writing `std::geo2d::Frame`, we can use a `use` statement to *import* the `Frame` sketch
from the standard library:

```mu,frame_use
use std::geo2d::Frame;

thickness = 1.2mm;
width     = 31.8mm;
height    = 15.8mm;

Frame(width, height, thickness);
```

It looks fine, so let's continue with the struts...
