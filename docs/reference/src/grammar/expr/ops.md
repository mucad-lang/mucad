# Operations

Operations combine values with unary and binary operators.

```mu,operations
a    = 1 + 2 * 3; // Binary operations for arithmetics.
ok   = -a < 7;    // Comparison, using the `==` operator.
ring = Circle(5mm) - Circle(2mm); // difference `-` of two circles
```

## Unary operations

The `-` operator is used to negate a value.
The `+` operator is used to signal a positive value, it has no semantic meaning besides that.
The `!` operator is used to negate a boolean value.

<!-- TODO Add table Precedence here -->

## Binary operators

Binary operators fall into three categories:

```mu,binary_op
arithmetic = 1 + 2 * 3 / 4;
comparison = true != false;
boolean    = true and false;
```

<!-- TODO Add table Precedence here -->

## Boolean operations on geometries

```mu,boolean_op
use std::ops::*;

{
    Rect(42mm) - Circle(r = 23mm); // Difference
    Rect(42mm) | Circle(r = 23mm); // Union
    Rect(42mm) & Circle(r = 23mm); // Intersection
}.align(Y).center();
```
