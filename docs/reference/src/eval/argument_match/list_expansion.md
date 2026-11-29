# List Expansion

A list as the argument for a parameter that is not a list results in one call for each element.

<!-- TODO: Write this section. -->

**To cover:**

- One call per element, and one model per call
- Several lists: the Cartesian product of their elements
- List expansion is not allowed for variadic calls

## List expansion

```mu,list_expansion
use std::geo2d::*;

Circle(r = [1, 2, 3]mm); // three circles
```

## Positional lists

```mu,positional_list_expansion
sketch Shape(x: Integer) {
    if x > 0 {
        Circle(radius = 5mm)
    } else {
        Rect(10mm)
    }
}

Shape([-1, 2]); // a rectangle and a circle
```
