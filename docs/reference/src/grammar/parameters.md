# Parameters

Parameters are the inputs for functions, workbenches and their initializers.

```mu,parameters
sketch Polygon(radius: Length, n = 6, center = (x = 0mm, y = 0mm)) {
    std::geo2d::Ngon(n, radius).std::ops::translate(x = center.x, y = center.y);
}

Polygon(5mm);
Polygon(5mm, n = 8);
```

## Type checks

A parameter needs a type or a default value, and the default value must have the type. An
integer is a scalar, too.

```mu,parameter_types
sketch A(x: Any) {}

sketch B(x: Scalar = 5) {}

sketch C(b: Bool = 1mm > 2mm) {}
```

```mu,parameter_type_errors
sketch A(x) {} // error: Parameter `x` needs a type or a default value

sketch B(x: Length = 5) {} // error: Type mismatch: Length != Integer

const SIZE = 10;

sketch C(x: Length = SIZE) {} // error: Type mismatch: Length != Integer

sketch D(b: Length = 1mm > 2mm) {} // error: Type mismatch: Length != Bool

fn f(x: Bool = 1mm) { // error: Type mismatch: Bool != Length
    return x;
}
```
