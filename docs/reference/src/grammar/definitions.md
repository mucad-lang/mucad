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

*Constants* are global values that can be used among modules remain constant at compile-time.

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

A `op` defines an operation on a geometry.
It is using `@input` as to describe the input geometry.

<!-- TODO:Nice but short op grammar example -->

> [!IMPORTANT]
> It might be that `self` instead of `@input` is used in future version of µcad.

## Function definitions

*Functions* are parametric definitions to compute vales.

<!-- TODO:Nice but short example -->

## Module definitions

*Modules* are namespace definitions.

There are inline modules `mod {}`.
There are file module `mod foo; // Include foo.mu`.

## Visibility qualifiers

All symbols can have optional visibility qualifier `pub`.
This expresses is visible from outside this module.
By default, all symbols are *private*.

<!-- TODO:Nice but short example for visibility -->

## Documentation and attributes

Symbol can be annotated with documentation `///` and attributes `#![...]`.

<!-- TODO:Nice but short example for visibility -->
