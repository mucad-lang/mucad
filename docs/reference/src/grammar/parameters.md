# Parameters

Parameters are the inputs of functions, workbenches and initializers.

<!-- TODO: Write this section. -->

**To cover:**

- Parameters with a type `radius: Length`
- Parameters with a default value `n = 3`, whose type is the type of the value
- Parameters with a type and a default value
- Parameters with tuple types, e.g. `center = (x = 0mm, y = 0mm)`
- How arguments are matched to parameters, see [Argument Matching](../eval/argument_match/README.md)

## Parameters

```mu,parameters?mode=compile
sketch Polygon(radius: Length, n = 6, center = (x = 0mm, y = 0mm)) {
    std::geo2d::Ngon(n, radius).std::ops::translate(x = center.x, y = center.y);
}

Polygon(5mm);
Polygon(5mm, n = 8);
```

## Type checks

A parameter needs a type or a default value, and the default value must have the type. An
integer is a scalar, too.

```mu,parameter_types?mode=compile
sketch A(x: Any) {}
sketch B(x: Scalar = 5) {}
sketch C(b: Bool = 1mm > 2mm) {}
```

```mu,parameter_type_errors?mode=compile
sketch A(x) {}                      // error: Parameter `x` needs a type or a default value
sketch B(x: Length = 5) {}          // error: Type mismatch: Length != Integer
const SIZE = 10;
sketch C(x: Length = SIZE) {}       // error: Type mismatch: Length != Integer
sketch D(b: Length = 1mm > 2mm) {}  // error: Type mismatch: Length != Bool
fn f(x: Bool = 1mm) { return x; }   // error: Type mismatch: Bool != Length
```
