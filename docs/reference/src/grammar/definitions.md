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

<!-- TODO:Nice but short sketch grammar example -->

### `part`

A `part` workbench defines a 3D geometry.

<!-- TODO:Nice but short part grammar example -->

### `op`

An `op` defines an operation on a geometry.
It uses `@input` to describe the input geometry.

<!-- TODO:Nice but short op grammar example -->

> [!IMPORTANT]
> It might be that `self` instead of `@input` is used in a future version of µcad.

## Function definitions

*Functions* are parametric definitions to compute values.

<!-- TODO:Nice but short example -->

## Module definitions

*Modules* are namespace definitions.

There are inline modules: `mod {}`.
There are file modules: `mod foo; // Include foo.mu`.

## Visibility qualifiers

All symbols can have the optional visibility qualifier `pub`.
It makes the symbol visible outside of its module.
By default, all symbols are *private*.

<!-- TODO:Nice but short example for visibility -->

## Documentation and attributes

Symbols can be annotated with documentation `///` and attributes `#![...]`.

<!-- TODO:Nice but short example for visibility -->
