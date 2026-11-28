# Expressions

An expression is a syntax element that is evaluated to a value, e.g. a number `42mm`, a list
`[1,2,3]`, a tuple `(x = 10.0, y = 10.0)` or a call to construct a model `Circle(42mm)`.

```mu,expressions
size   = 10mm;     // Literals
half   = size / 2; // Binary operations for arithmetics.
point  = (x = half, y = 0mm); // Tuple expressions
circle = Circle(r = half).translate(x = point.x); // Calls and method call to express models.
kind   = if size > 5mm { // If expressions
    "large"
} else {
    "small"
};
```
