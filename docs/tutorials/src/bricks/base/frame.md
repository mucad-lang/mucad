# Creating the frame

The first geometry we want to construct is the frame of the brick's base.
It consists of an outer and an inner rectangle.

The outer frame is a rectangle with a `width = 31.8mm` and a `height = 15.8mm`.
From that we will derive the inner frame by using `thickness = 1.2mm` as parameter.

## Creating a rectangle

To construct a rectangle in µcad, we use a sketch with the name `Rect`.

Open the [playground](https://play.mucad.org) and enter the following code:

```mu,rect
Rect(width = 31.8mm, height = 15.8mm);
```

The above statement constructs a *sketch* `Rect`
with the parameters `width` and `height` and its values `31.8mm` and `15.8mm`, respectively.

All values are attached to a unit (like `mm` in the above code).
Units are a core syntax feature of µcad.
A unit implicitly defines the type (e.g. using `mm` will lead to a `Length` type).

In µcad, statements end with a semicolon (`;`).
Executing this statement will eventually construct the rectangle.

## Creating a second rectangle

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
width = 31.8mm;
height = 15.8mm;

Rect(width = width, height = height);
```

Although the measurements of these rectangles are correct, our intention was to create a
frame in which the both rectangles define the boundary of the frame.

To achieve this, we will use an *operation* to combine them.

## Grouping statements

The first step is to bundle the rectangles into a *group* with curly brackets `{}`.
So let's put some around the frame's rectangles.

```mu,group
thickness = 1.2mm;
width = 31.8mm;
height = 15.8mm;
{
    Rect(width, height);
    Rect(width = width - 2 * thickness, height = height - 2 * thickness);
}
```

As you can see, there is no `;` after the braces.

The visual output did not change by using the group braces.
However, now we can combine both rectangles by using an *operation*.

## Manipulate geometry with *Operations*

In µcad, the operation to *subtract a geometry* from one another is called [`subtract`].
In our case, we want to subtract the *outer part* by the *inner part* in our frame group:

```mu,subtract
thickness = 1.2mm;
width = 31.8mm;
height = 15.8mm;
{
    Rect(width, height);
    Rect(width = width - 2 * thickness, height = height - 2 * thickness);
}.subtract(); // Apply the operation.
```

Now the semicolon is back, because we added the operation.

# Naming models

During the design process, we will add more geometry to our design.
Therefore, it is useful to identify each sub-geometry by a name.
In the next we want to give the rectangle a name `outer`, so we can identify it more easily:

```mu,assignment
outer = Rect(width = 31.8mm, height = 15.8mm);
```

By adding `outer =` to the call `Rect(..)`, we have created an [*assignment*](../structure/assignments.md).
Now, the output rectangle will be stored in the value `outer`.
However, when you try to export the code from the viewer, you will notice that nothing can be exported.

Why? Because in µcad, assignments are not part of the output geometry.
A second statement `outer;` is needed to output the geometry stored in the `outer` value.

```mu,output
outer = Rect(width = 31.8mm, height = 15.8mm);
outer;
```

Naming the rectangles leads to some better readability but the code will get quite a bit longer, because
for each rectangle we now need a second statement to render them.

This makes more sense, if you use an *Operator* (`-`) instead of an *Operation* (`subtract()`) to combine them.

```mu,operator
thickness = 1.2mm;
width = 31.8mm;
height = 15.8mm;

// name both rectangles
outer = Rect(width, height);
inner = Rect(width = width - 2 * thickness, height = height - 2 * thickness);

// what was { .. }.subtract() before:
outer - inner;
```

# Finish the frame

Now we have successfully created a model which describes the frame by the difference of two rectangles.

At first glance, it might seem a bit cumbersome to go through multiple steps just to create a simple frame.

However, this example was intentionally designed to introduce you to the fundamental concepts of µcad - such as *workbenches*, *operations* and *groups*.
Those foundational steps give you a clearer understanding of how µcad works under the hood.

Fortunately, µcad has a ready-to-go sketch in the `std` library to construct a frame geometry like
we have constructed: the `std::geo2d::Frame` sketch.
Using it, we can achieve the same result as before but with a much simpler expression:

```mu,frame
thickness = 1.2mm;
width = 31.8mm;
height = 15.8mm;

// Construct a frame
std::geo2d::Frame(width, height, thickness);
```

Instead of writing `std::geo2d::Frame`, we can use a `use` statement to *import* the `Frame` sketch from the standard library:

```mu,frame
use std::geo2d::Frame;

thickness = 1.2mm;
width = 31.8mm;
height = 15.8mm;

Frame(width, height, thickness);
```

It looks fine, so let's continue with the struts...
