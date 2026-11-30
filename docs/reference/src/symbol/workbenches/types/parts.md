# Parts

A part creates 3D geometry.

```mu,part
part Puck(radius: Length, height: Length) {
    std::geo2d::Circle(radius).std::ops::extrude(height);
}

Puck(5mm, 2mm);
```

<!-- TODO -->
