# Functions

A function computes a value from its arguments.

<!-- TODO -->

```mu,function
fn area(r: Length) -> Area {
    return r * r * std::math::PI;
}

a = area(2mm);
```

## Function in a workbench

```mu,workbench_function
use std::geo2d::*;

sketch Ring(outer: Length, inner: Length) {
    fn disc(r: Length) {
        return Circle(r);
    }

    disc(outer) - disc(inner);
}

Ring(5mm, 3mm);
```

## Function in a module

```mu,module_function
mod math {
    pub fn double(x: Length) -> Length {
        return x * 2;
    }
}

d = math::double(2mm);
```

## Local variables

The local variables of a function are *shadowed*, which means they can be assigned again, unlike properties in workbenches.

```mu,local_reassignment
fn f() -> Integer {
    a = 5;
    a = a * 2;
    a
}

assert_eq(f(), 10);
```
