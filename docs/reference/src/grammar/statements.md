# Statements

Statements are the steps of a program, of a workbench or of a function, separated by `;`.

<!-- TODO: Write this section. -->

**To cover:**

- Expression statements, e.g. a call, which creates a model
- Assignments `name = expression;` and with a type `name: Length = …;`
- Constants `const NAME = …;` and properties `prop name = …;`
- `use` statements, see [Aliases](../symbol/use.md)
- `return` in functions
- The tail expression of a body, without `;`
- Which statements are allowed where, e.g. no `prop` in functions

## Statements

```mu,statements?mode=compile
use std::geo2d::*;

const SIZE = 10mm;
half: Length = SIZE / 2;
Circle(r = half);
```

## Type checks

The value of an assignment, a property or a constant with a type must have the type.

```mu,typed_statements?mode=compile
const A: Length = 5mm;
const B: Scalar = 5;
const C: Bool = 1mm > 2mm;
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

```mu,typed_statement_errors?mode=compile
const A: Length = 5;                       // error: Type mismatch: Length != Integer
const B = 1mm;
const C: Bool = B;                         // error: Type mismatch: Bool != Length
const D: Length = 1mm > 2mm;               // error: Type mismatch: Length != Bool
x: Bool = 1mm;                             // error: Type mismatch: Bool != Length
sketch E() { x: Length = true; x; }        // error: Type mismatch: Length != Bool
sketch F() { prop x: Bool = 2mm; }         // error: Type mismatch: Bool != Length
sketch G() { { y: Length = 1mm > 2mm; y; } } // error: Type mismatch: Length != Bool
sketch H() { const X: Length = true; }     // error: Type mismatch: Length != Bool
fn f() { x: Length = 1mm > 2mm; x }        // error: Type mismatch: Length != Bool
fn g() { if true { y: Bool = 3; return y; } false } // error: Type mismatch: Bool != Integer
sketch I() {}
z: Length = I();                           // error: Type mismatch: Length != Model(2D)
```
