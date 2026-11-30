# Operations

An operation transforms the models, which it is called on, which are its `@input`.

```mu,operation
op twice(distance: Length) {
    @input.translate(x = [0mm, distance]);
}

Circle(r = 2mm).twice(5mm);
```

> [!IMPORTANT]
> It might be that `self` instead of `@input` is used in a future version of µcad.

<!-- TODO -->
