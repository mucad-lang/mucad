# Function Results

A function returns its result with `return` or as the tail expression of its body.

<!-- TODO: Write this section. -->

**To cover:**

- `return expression;`
- The tail expression without `;`
- Several `return` statements, e.g. in `if`
- Functions without result

## Results

```mu,function_results?mode=compile
fn sign(x: Scalar) -> Scalar {
    if x < 0 {
        return -1;
    }
    1
}

s = sign(-2.0);
```
