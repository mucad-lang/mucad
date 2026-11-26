# Literals

Literals are values written directly in the source code.

```mu,literals
i = 42;      // Integer literal
s = 1.5;     // Quantity literal of type `Scalar` without a unit.
p = 50%;     // Quantity literal of type `Scalar` with percent unit `%`.
l = 4.2mm;   // Quantity literal of type `Length` with length unit `mm`.
a = 90°;     // Quantity literal of type `Angle` with an angle unit `°`.
b = true;    // Boolean literal
t = "text";  // String literal
```

> **NOTE**:
> * String literals become format strings, if they have expression inside `{}`. See: [Format strings](./format_string.md).
