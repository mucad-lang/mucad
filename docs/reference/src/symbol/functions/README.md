# Functions

A function computes a value from its arguments.

<!-- TODO: Write this section. -->

**To cover:**

- `fn name(parameters) -> Type { … }`
- Functions cannot create models, unlike workbenches
- The result type and its check
- Recursion

## Function

```mu,function?mode=compile
fn area(r: Length) -> Area {
    return r * r * std::math::PI;
}

a = area(2mm);
```
