# Statements

*Statements* are instructions or definitions of a µcad program.

```mu,statements
use std::geo2d::Circle;  // An alias definition
const SIZE   = 10mm;     // A constant definition
half: Length = SIZE / 2; // An local assignment statement
Circle(r = half);        // An expression statement
```

An instruction is evaluated at runtime, whereas a definition is evaluated at compile time.
Statements that do NOT end with `{}` must end with a `;`.

Statements might behave differently depending on whether they are in a workbench
context or a function context.

## Type checks

The value of an assignment, a property or a constant with a type must have the type.

```mu,typed_statements
const A   = 5mm;
const B   = 5;
const C   = 1mm > 2mm;
x: Length = 1mm;
y: Scalar = 1;

sketch S() {
    prop p: Length = 1mm;
}

fn f() {
    l: Length = 1mm;
    l
}

part P() {}

m: Model = P();
```
