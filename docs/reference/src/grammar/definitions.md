# Definitions

Definitions are statements that create named symbols: functions, workbenches, modules and constants.
Each definition will become a [Symbol](mu://ref/symbol).
A definition must have a unique keyword (`fn`, `part`, `mod`), can have documentation (`///`) and qualifier (`pub`).

```mu,definitions
/// Function definition to calculate the area of a circle.
fn area(r: Length) -> Area {
    return r * r * std::math::PI;
}

/// Workbench defintion for a disc with a radius.
pub sketch Disc(radius: Length) {
    std::geo2d::Circle(radius);
}

/// A private module definition.
mod shapes {
    /// A public constant definition.
    pub const SIZE = 10mm;
}

Disc(radius = shapes::SIZE);
```

## Constant definitions

```mu

```

## Workbench definitions

A `Workbench` is 


```

```

## Function definitions

```

```

## Module definitions

## 

<!-- TODO: Write this section. -->

**To cover:**

- Functions `fn`, see [Functions](../symbol/functions/README.md)
- Workbenches `sketch`, `part` and `op`, see [Workbenches](../symbol/workbenches/README.md)
- Modules `mod name { … }` and `mod name;`, see [Modules](../symbol/modules/README.md)
- Constants `const`
- Visibility `pub`, see [Visibility](../symbol/visibility.md)
- Doc comments and attributes in front of definitions

## Definitions
