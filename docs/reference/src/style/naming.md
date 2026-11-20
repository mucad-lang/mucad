# Naming Convention

Names show the kind of a symbol.

<!-- TODO: Write this section. -->

**To cover:**

- `UpperCamelCase` for workbenches (`sketch`, `part`), e.g. `CsgCube`
- `snake_case` for functions, operations, modules, parameters and variables
- `SCREAMING_SNAKE_CASE` for constants
- Short names of parameters and their first letters, see [Argument Matching](../eval/argument_match/README.md)

## Names

```mu,naming?mode=compile
const WALL = 2mm;

fn inner_size(size: Length) -> Length {
    return size - 2 * WALL;
}

sketch HollowSquare(size: Length) {
    std::geo2d::Rect(size) - std::geo2d::Rect(inner_size(size));
}

HollowSquare(10mm);
```
