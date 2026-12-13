# Twigs

The snowflake branches have no twigs yet.
Let's consider a single branch only first.

```mu
sketch Branch(length: Length) {
    std::geo2d::Segment(length);
}

Branch(50mm);
```

Now, let's make two twigs by rotating another [`Segment`](`std::geo2d::Segment`) in two directions
and translation:

```mu
const ANGLE = 60°;

sketch Branch(length: Length) {
    std::geo2d::Segment(length);

    // Construct two twigs.
    l = length / 2;
    std::geo2d::Segment(l).rotate([-ANGLE, ANGLE]).translate(x = l);
}

Branch(50mm);
```

But can we use recursion?
Let's explore that next.
