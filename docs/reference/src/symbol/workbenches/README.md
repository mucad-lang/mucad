# Workbenches

A *workbench* creates parametric models.

A `sketch` creates 2D geometry, a `part` 3D geometry, and an `op` transforms models, see
[Workbench Types](./types/README.md).

<!-- TODO -->

```mu
const HEARTS     = 20;
const HEART_BEAT = 60mm;

// A sketch workbench to define a 2D shape.
sketch My2DHeart(size: Length) {
    r = size / 3;
    Circle(d = size).translate(x = [r, -r], y = r) | Rect(size * 99.8%).rotate(45°);
}

// A part workbench to define a 3D model.
part My3DHeart(size: Length, depth = 10mm) {
    My2DHeart(size).extrude(depth).heart_op([1..HEARTS]);
}

// An operation to apply a transform on a shape.
op heart_op(n: Integer) {
    wave = std::math::sin(n * 360° / HEARTS) * HEART_BEAT;
    @input.translate(x = n * HEART_BEAT, y = wave * 8, z = wave * 2);
}

#[color = "red"]
My3DHeart(50mm);
```
