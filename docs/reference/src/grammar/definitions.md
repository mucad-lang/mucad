# Definitions

Definitions are statements that create named symbols: functions, workbenches, modules and constants.
Each definition will become a [Symbol](mu://ref/symbol). A definition must have a keyword
(e.g. `fn`, `part`, `mod`), can have documentation (`///`) and an optional qualifier (`pub`).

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

*Constants* are global values that can be used across modules and remain constant at compile time.

```mu
const ANSWER = 42; // A value that is constant during evaluation.
```

## Workbench definitions

*Workbenches* are definitions to describe parametric building plans for geometries.
See [Workbenches](../symbol/workbenches/README.md) for more information.

### `sketch`

A `sketch` workbench defines a 2D geometry.

```mu,sketch_definition
sketch Ring(outer: Length, inner: Length) {
    std::geo2d::Circle(r = outer) - std::geo2d::Circle(r = inner);
}

Ring(outer = 5mm, inner = 3mm);
```

### `part`

A `part` workbench defines a 3D geometry.

```mu,part_definition
part Pillar(radius: Length, height: Length) {
    std::geo3d::Cylinder(r = radius, h = height);
}

Pillar(radius = 2mm, height = 10mm);
```

### `op`

An `op` defines an operation on a geometry.
It uses `@input` to describe the input geometry.

```mu,op_definition
op pair(distance: Length) {
    @input.translate(x = [-distance / 2, distance / 2]);
}

std::geo2d::Rect(2mm).pair(distance = 5mm);
```

> [!IMPORTANT]
> It might be that `self` instead of `@input` is used in a future version of µcad.

## Function definitions

*Functions* are parametric definitions to compute values.

```mu,function_definition
fn perimeter(width: Length, height: Length) -> Length { 2 * (width + height) }

std::assert_eq(perimeter(3mm, 4mm), 14mm);
```

## Module definitions

*Modules* are namespace definitions.

There are inline modules: `mod {}`.
There are file modules: `mod foo; // Include foo.mu`.

## Visibility qualifiers

All symbols can have the optional visibility qualifier `pub`.
It makes the symbol visible outside of its module.
By default, all symbols are *private*.

```mu,visibility_qualifiers
mod parts {
    pub const SIZE = 10mm;
    const MARGIN   = 1mm; // Private, only visible in `parts`.

    pub sketch Square() {
        std::geo2d::Rect(SIZE - MARGIN);
    }
}

parts::Square();
```

## Documentation and attributes

Symbols can be annotated with documentation `///` and attributes `#![...]`.

```mu,documentation_and_attributes
/// A disc with a radius.
#[experimental]
pub sketch Disc(radius: Length) {
    std::geo2d::Circle(radius);
}

#[color = "red"]
Disc(radius = 5mm);
```
