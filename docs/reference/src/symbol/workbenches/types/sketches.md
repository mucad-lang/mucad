# Sketches

A sketch creates 2D geometry.

<!-- TODO: Write this section. -->

**To cover:**

- `sketch Name(…) { … }`
- 2D primitives and boolean operations

## Sketch

```mu,sketch?mode=compile
sketch Ring(outer: Length, inner: Length) {
    std::geo2d::Circle(r = outer) - std::geo2d::Circle(r = inner);
}

Ring(5mm, 3mm);
```
