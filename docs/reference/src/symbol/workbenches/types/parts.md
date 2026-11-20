# Parts

A part creates 3D geometry.

<!-- TODO: Write this section. -->

**To cover:**

- `part Name(…) { … }`
- 3D primitives and extruded sketches

## Part

```mu,part?mode=compile
part Puck(radius: Length, height: Length) {
    std::geo2d::Circle(radius).std::ops::extrude(height);
}

Puck(5mm, 2mm);
```
