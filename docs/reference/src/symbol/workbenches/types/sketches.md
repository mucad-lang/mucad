# Sketches

A sketch creates 2D geometry.

## Sketch

```mu,sketch
sketch Ring(outer: Length, inner: Length) {
    Circle(r = outer) - Circle(r = inner);
}

Ring(5mm, 3mm);
```

<!-- TODO -->
