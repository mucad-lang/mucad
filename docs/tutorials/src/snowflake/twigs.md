# Twigs

The snowflake branches have no twigs yet.
Let's consider a single branch only first:

```mu
sketch Branch(length: Length) {
    std::geo2d::Segment(length);
}

Branch(50mm);
```

Now, let's make two twigs. Let's rotating a [`Segment`](`std::geo2d::Segment`) of a length `l` in
two directions (`[-ANGLE, ANGLE]`) and then translate it by `l`:

```mu
const ANGLE = 60°;

sketch Branch(length: Length) {
    std::geo2d::Segment(length);

    // Construct two twigs, but using list expansion.
    l = length / 2;
    std::geo2d::Segment(l)
        .rotate([-ANGLE, ANGLE]) // A twig on each side.
        .translate(x = l);
}

Branch(50mm);
```

But can we use recursion to create a fractal-like snowflake?
Let's explore that next.
