# Initializers

Initializers are alternative parameter lists of a workbench, which set its parameters.

<!-- TODO: Write this section. -->

**To cover:**

- `init(parameters) { … }` and that it must set all parameters of the building plan
- Choosing an initializer by the arguments, see [Match Priorities](../../../eval/argument_match/priorities.md)
- Doc comments of initializers

## Initializer

```mu,initializer?mode=compile
sketch Square(width: Length, height: Length) {
    init(size: Length) {
        width = size;
        height = size;
    }

    std::geo2d::Rect(width, height);
}

Square(size = 5mm);
```
