# Naming Convention

The naming convention defines the way symbols are named (lower case, upper case) in µcad.
The general guideline is that a name should show the kind of a symbol.

```mu,naming
const WALL = 2mm; // `UPPER_CASE` tells that this is a constant.

sketch HollowSquare(size: Length) {
    Rect(size) - Rect(size - 2 * WALL); // You can distinguish variables and constants by their
                                        // case!
}

HollowSquare(10mm);
```

| Symbol Kind | Case Style | Examples | Notes |
| :--- | :--- | :--- | :--- |
| Workbenches (`sketch`, `part`) | `UpperCamelCase` | `CsgCube`, `HollowSquare` | Represents workbenches in upper camel case. |
| Functions | `snake_case` | `inner_size` | Standard lowercase with underscores. |
| Operations | `snake_case` | — | Lowercase with underscores. |
| Modules | `snake_case` | `std::geo2d` | Lowercase with underscores. |
| Variables | `snake_case` | — | Lowercase with underscores. |
| Constants | `SCREAMING_SNAKE_CASE` | `WALL` | Uppercase with underscores. |
