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
