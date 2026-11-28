# Match Errors

A call fails, if its arguments do not match the parameters.

<!-- TODO: Write this section. -->

**To cover:**

- Missing arguments
- Unexpected named and positional arguments
- Ambiguous short names, e.g. `f` for `foo` and `foz`
- Arguments given twice, e.g. as `r` and `radius`

## Unexpected argument

```mu,unexpected_argument
use std::geo2d::*;

Circle(5mm, foo = 1); // error: Workbench `std::geo2d::Circle` cannot find initialization for those
                      // arguments
```

## Ambiguous and unknown arguments

```mu,ambiguous_argument
fn f(foo: Integer, foz: Integer) { foo + foz }
x = f(f = 10, foz = 1); // error: Argument match error: Argument `f` is ambiguous: foo,foz
```

```mu,no_initialization
std::geo2d::Circle(foo = 1mm); // error: Workbench `std::geo2d::Circle` cannot find initialization
                               // for those arguments
```
