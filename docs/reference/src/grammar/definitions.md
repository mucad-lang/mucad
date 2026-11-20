# Definitions

Definitions create named symbols: functions, workbenches, modules and constants.

<!-- TODO: Write this section. -->

**To cover:**

- Functions `fn`, see [Functions](../symbol/functions/README.md)
- Workbenches `sketch`, `part` and `op`, see [Workbenches](../symbol/workbenches/README.md)
- Modules `mod name { … }` and `mod name;`, see [Modules](../symbol/modules/README.md)
- Constants `const`
- Visibility `pub`, see [Visibility](../symbol/visibility.md)
- Doc comments and attributes in front of definitions

## Definitions

```mu,definitions?mode=compile
/// The area of a circle.
fn area(r: Length) -> Area {
    return r * r * std::math::PI;
}

/// A disc with a radius.
pub sketch Disc(radius: Length) {
    std::geo2d::Circle(radius);
}

mod shapes {
    pub const SIZE = 10mm;
}

Disc(radius = shapes::SIZE);
```
